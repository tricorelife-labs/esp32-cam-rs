//! Pure-Rust OV2640 camera sensor driver.
//!
//! 实现 [`esp32_cam_traits::CameraSensor`] trait，可与 `esp32-cam` 主 crate 配合使用。
//!
//! # OV2640 关键参数
//!
//! - 分辨率：UXGA (1600×1200) ~ QQVGA (160×120)
//! - 输出格式：RGB565 / YUV422 / **JPEG（硬件编码）** / 8-bit Bayer RAW
//! - 接口：8-bit DVP 并行 + SCCB（类 I²C，地址 0x30 7-bit）
//! - 工作时钟：XCLK 10–48MHz（推荐 24MHz）
//!
//! # 寄存器 bank 切换
//!
//! OV2640 有两个寄存器 bank（DSP / Sensor），通过寄存器 `0xFF` (BANK_SEL) 切换：
//! - `0xFF = 0x00` → DSP bank
//! - `0xFF = 0x01` → Sensor bank
//!
//! # 用法
//!
//! ```ignore
//! use esp32_cam_ov2640::Ov2640;
//! use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat};
//!
//! let i2c = /* embedded-hal I2c 实现 */;
//! let mut sensor = Ov2640::new(i2c);
//! sensor.init()?;
//! sensor.set_framesize(Framesize::QVGA)?;
//! sensor.set_format(PixelFormat::Jpeg)?;
//! ```

#![no_std]

mod init_table;
mod regs;
mod sccb;

pub use regs::*;

use embedded_hal::i2c::I2c;
use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat, Resolution, SensorInfo, SensorKind};

/// OV2640 7-bit I²C 地址。
pub const I2C_ADDR: u8 = 0x30;

/// 厂商 Product ID（高字节 0x26 + 低字节 0x42）。
pub const PRODUCT_ID: u16 = 0x2642;

/// 独立的探测函数（不需要构造 driver）。
///
/// 这是 `CameraSensor::probe` 的"自由函数"版本，供 `esp32-cam-detect` 等
/// 上层 crate 在自动检测场景下调用 —— 因为此时还没有 I2C 类型参数化的
/// `Ov2640<I2C>` 实例。
pub fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
    sccb::write_reg(i2c, I2C_ADDR, regs::BANK_SEL, regs::BANK_SENSOR)?;
    let pid_h = sccb::read_reg(i2c, I2C_ADDR, regs::REG_PID)?;
    let pid_l = sccb::read_reg(i2c, I2C_ADDR, regs::REG_VER)?;
    let pid = ((pid_h as u16) << 8) | (pid_l as u16);
    Ok(pid == PRODUCT_ID)
}

/// OV2640 driver。持有 I2C 所有权。
pub struct Ov2640<I2C> {
    i2c: I2C,
    width: u16,
    height: u16,
    format: PixelFormat,
    /// 当前 aspect ratio 索引（在 `init_table::RATIO_TABLE` 中查表）。
    /// 默认 0 = 4:3。
    aspect_ratio_idx: u8,
}

#[derive(Debug)]
pub enum Error<E: core::fmt::Debug> {
    /// 底层 I2C / SCCB 通信错误。
    I2c(E),
    /// 读到的 PID 与 OV2640 不符。
    WrongSensor { expected: u16, got: u16 },
    /// 不支持的分辨率（OV2640 最大 UXGA）。
    UnsupportedResolution,
    /// 不支持的格式（如 Raw10）。
    UnsupportedFormat,
}

impl<I2C> Ov2640<I2C> {
    /// 创建新实例。此时尚未做任何硬件交互，需要再调用 `init`。
    pub const fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            width: 0,
            height: 0,
            format: PixelFormat::Rgb565,
            aspect_ratio_idx: 0, // 4:3
        }
    }

    /// 释放 I2C 所有权。
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// 选择 aspect ratio（0..9，对应 4:3, 3:2, 16:10, 5:3, 16:9, 21:9, 5:4, 1:1, 9:16）。
    /// 影响后续的 `set_framesize` 调用。
    pub fn set_aspect_ratio(&mut self, idx: u8) {
        if (idx as usize) < init_table::RATIO_TABLE.len() {
            self.aspect_ratio_idx = idx;
        }
    }
}

impl<I2C: I2c> Ov2640<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    fn write_reg(&mut self, reg: u8, val: u8) -> Result<(), Error<I2C::Error>> {
        sccb::write_reg(&mut self.i2c, I2C_ADDR, reg, val).map_err(Error::I2c)
    }

    fn read_reg(&mut self, reg: u8) -> Result<u8, Error<I2C::Error>> {
        sccb::read_reg(&mut self.i2c, I2C_ADDR, reg).map_err(Error::I2c)
    }

    fn write_regs(&mut self, regs: &[(u8, u8)]) -> Result<(), Error<I2C::Error>> {
        for &(reg, val) in regs {
            self.write_reg(reg, val)?;
        }
        Ok(())
    }

    fn select_bank(&mut self, bank: u8) -> Result<(), Error<I2C::Error>> {
        self.write_reg(regs::BANK_SEL, bank)
    }

    /// 设置 DSP 缩放窗口 + 输出尺寸。对应 C 驱动的 `set_window`。
    ///
    /// 参数：
    /// - `offset_x` / `offset_y`：在传感器内部坐标系中的偏移（已按 mode 缩放过）
    /// - `max_x` / `max_y`：传感器输出窗口大小（已按 mode 缩放过）
    /// - `w` / `h`：DSP 缩放后的最终输出大小
    fn write_window(
        &mut self,
        offset_x: u16,
        offset_y: u16,
        max_x: u16,
        max_y: u16,
        w: u16,
        h: u16,
    ) -> Result<(), Error<I2C::Error>> {
        // C 驱动里把所有值再除以 4
        let max_x = max_x / 4;
        let max_y = max_y / 4;
        let w = w / 4;
        let h = h / 4;

        // VHYX 寄存器是把 max_y / max_x / offset_y / offset_x 的高位拼成一字节
        let vhyx = (((max_y >> 1) & 0x80)
            | ((offset_y >> 4) & 0x70)
            | ((max_x >> 5) & 0x08)
            | ((offset_x >> 8) & 0x07)) as u8;

        let test = ((max_x >> 2) & 0x80) as u8;
        let zmhh = (((h >> 6) & 0x04) | ((w >> 8) & 0x03)) as u8;

        let win_regs: &[(u8, u8)] = &[
            (regs::BANK_SEL, regs::BANK_DSP),
            (regs::HSIZE, (max_x & 0xFF) as u8),
            (regs::VSIZE, (max_y & 0xFF) as u8),
            (regs::XOFFL, (offset_x & 0xFF) as u8),
            (regs::YOFFL, (offset_y & 0xFF) as u8),
            (regs::VHYX, vhyx),
            (regs::TEST, test),
            (regs::ZMOW, (w & 0xFF) as u8),
            (regs::ZMOH, (h & 0xFF) as u8),
            (regs::ZMHH, zmhh),
        ];
        self.write_regs(win_regs)
    }

    /// 计算并写入 PCLK / CLKRC 时钟分频寄存器。
    ///
    /// 与 C 驱动 `set_window` 中的 `ov2640_clk_t c` 计算逻辑等价。
    fn write_clock(
        &mut self,
        mode: init_table::SensorMode,
        is_jpeg: bool,
    ) -> Result<(), Error<I2C::Error>> {
        // CLKRC: bit7 = clk_2x, bit6 = reserved (0), bits[5:0] = clk_div
        // R_DVP_SP: bit7 = pclk_auto, bits[6:0] = pclk_div
        let (clk_2x, clk_div, pclk_auto, pclk_div): (u8, u8, u8, u8) = if is_jpeg {
            let pclk = if mode == init_table::SensorMode::Uxga {
                12
            } else {
                8
            };
            (0, 0, 0, pclk)
        } else {
            // 非 JPEG：ESP32-S3 下 clk_2x = 1
            let mut clk_div = 7;
            let mut pclk = 8;
            if mode == init_table::SensorMode::Cif {
                clk_div = 3;
            } else if mode == init_table::SensorMode::Uxga {
                pclk = 12;
            }
            (1, clk_div, 1, pclk)
        };

        let clkrc = (clk_2x << 7) | (clk_div & 0x3F);
        let r_dvp_sp = (pclk_auto << 7) | (pclk_div & 0x7F);

        self.select_bank(regs::BANK_SENSOR)?;
        self.write_reg(regs::CLKRC, clkrc)?;
        self.select_bank(regs::BANK_DSP)?;
        self.write_reg(regs::R_DVP_SP, r_dvp_sp)?;
        Ok(())
    }
}

impl<I2C: I2c> CameraSensor for Ov2640<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    type Error = Error<I2C::Error>;

    fn info(&self) -> SensorInfo {
        SensorInfo {
            kind: SensorKind::Ov2640,
            name: "OV2640",
            vendor: "OmniVision",
            max_framesize: Framesize::UXGA,
            i2c_address: I2C_ADDR,
            pid: PRODUCT_ID,
            supports_jpeg_hw: true,
        }
    }

    fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
        crate::probe(i2c)
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        // 1. 软复位
        self.select_bank(regs::BANK_SENSOR)?;
        self.write_reg(regs::COM7, regs::COM7_SRST)?;
        // 复位后建议至少等 5ms。这里不引入 delay 依赖，让用户在 Camera 层处理 timing。

        // 2. 写入完整初始化寄存器表
        self.write_regs(init_table::DEFAULT_REGS)?;

        // 3. 验证 PID
        self.select_bank(regs::BANK_SENSOR)?;
        let pid_h = self.read_reg(regs::REG_PID)?;
        let pid_l = self.read_reg(regs::REG_VER)?;
        let got = ((pid_h as u16) << 8) | (pid_l as u16);
        if got != PRODUCT_ID {
            return Err(Error::WrongSensor {
                expected: PRODUCT_ID,
                got,
            });
        }

        // 4. 默认 CIF 配置已经由 init_table 设置（含 PCLK / IMAGE_MODE 等）
        self.width = 400;
        self.height = 296;
        self.format = PixelFormat::Rgb565;
        Ok(())
    }

    fn set_framesize(&mut self, fs: Framesize) -> Result<Framesize, Self::Error> {
        if matches!(fs, Framesize::QXGA | Framesize::QSXGA) {
            return Err(Error::UnsupportedResolution);
        }

        let (w, h) = fs.dims();
        let mode = init_table::SensorMode::for_framesize(fs);

        // 根据 aspect ratio 取 ratio table
        let (mut offset_x, mut offset_y, mut max_x, mut max_y) =
            init_table::RATIO_TABLE[self.aspect_ratio_idx as usize];

        // 按模式缩放（C 驱动 set_framesize 的逻辑）
        match mode {
            init_table::SensorMode::Cif => {
                max_x /= 4;
                max_y /= 4;
                offset_x /= 4;
                offset_y /= 4;
                if max_y > 296 {
                    max_y = 296;
                }
            }
            init_table::SensorMode::Svga => {
                max_x /= 2;
                max_y /= 2;
                offset_x /= 2;
                offset_y /= 2;
            }
            init_table::SensorMode::Uxga => {}
        }

        let is_jpeg = self.format == PixelFormat::Jpeg;

        // C 驱动 set_window 顺序：
        // 1. R_BYPASS = DSP_BYPAS (DSP 旁路)
        // 2. 写 settings_to_<mode>
        // 3. 写 window 寄存器组
        // 4. 写 CLKRC + R_DVP_SP
        // 5. R_BYPASS = DSP_EN (启用 DSP)
        self.select_bank(regs::BANK_DSP)?;
        self.write_reg(regs::R_BYPASS, regs::R_BYPASS_DSP_BYPAS)?;
        self.write_regs(mode.settings())?;
        self.write_window(offset_x, offset_y, max_x, max_y, w, h)?;
        self.write_clock(mode, is_jpeg)?;
        self.select_bank(regs::BANK_DSP)?;
        self.write_reg(regs::R_BYPASS, regs::R_BYPASS_DSP_EN)?;

        // C 驱动里这里 vTaskDelay(10ms)。我们让 Camera 层处理时序。

        // 改变分辨率后必须重写 pixformat（C 驱动注释明确说明）
        let fmt = self.format;
        self.set_format(fmt)?;

        self.width = w;
        self.height = h;
        Ok(fs)
    }

    fn set_format(&mut self, fmt: PixelFormat) -> Result<(), Self::Error> {
        if matches!(fmt, PixelFormat::Raw10) {
            return Err(Error::UnsupportedFormat);
        }
        self.write_regs(init_table::format_regs(fmt))?;
        self.format = fmt;
        Ok(())
    }

    fn current_resolution(&self) -> Resolution {
        Resolution::new(self.width, self.height)
    }

    fn current_bytes_per_pixel(&self) -> u8 {
        self.format.bytes_per_pixel()
    }

    fn soft_reset(&mut self) -> Result<(), Self::Error> {
        self.select_bank(regs::BANK_SENSOR)?;
        self.write_reg(regs::COM7, regs::COM7_SRST)
    }

    fn set_flip(&mut self, horizontal: bool, vertical: bool) -> Result<(), Self::Error> {
        let mut val = regs::REG04_DEFAULT;
        if horizontal {
            val |= regs::REG04_HFLIP_IMG;
        }
        if vertical {
            val |= regs::REG04_VFLIP_IMG;
        }
        self.select_bank(regs::BANK_SENSOR)?;
        self.write_reg(regs::REG04, val)
    }

    fn set_brightness(&mut self, value: i8) -> Result<(), Self::Error> {
        let level = (value + 2).clamp(0, 4) as usize;
        let regs = &init_table::BRIGHTNESS_REGS[level];
        let header = init_table::BRIGHTNESS_HEADER;
        self.select_bank(regs::BANK_DSP)?;
        for i in 0..5 {
            self.write_reg(header[i], regs[i])?;
        }
        Ok(())
    }

    fn set_contrast(&mut self, value: i8) -> Result<(), Self::Error> {
        let level = (value + 2).clamp(0, 4) as usize;
        let regs = &init_table::CONTRAST_REGS[level];
        let header = init_table::CONTRAST_HEADER;
        self.select_bank(regs::BANK_DSP)?;
        for i in 0..7 {
            self.write_reg(header[i], regs[i])?;
        }
        Ok(())
    }

    fn set_saturation(&mut self, value: i8) -> Result<(), Self::Error> {
        let level = (value + 2).clamp(0, 4) as usize;
        let regs = &init_table::SATURATION_REGS[level];
        let header = init_table::SATURATION_HEADER;
        self.select_bank(regs::BANK_DSP)?;
        for i in 0..5 {
            self.write_reg(header[i], regs[i])?;
        }
        Ok(())
    }
}
