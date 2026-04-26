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
//! # SCCB 寻址特性
//!
//! OV2640 有两个寄存器 bank（DSP / Sensor），通过寄存器 `0xFF` 切换：
//! - `0xFF = 0x00` → DSP bank
//! - `0xFF = 0x01` → Sensor bank
//!
//! 读 PID/VER 必须先切到 Sensor bank。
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

mod regs;
mod init_table;
mod sccb;

pub use regs::*;

use embedded_hal::i2c::I2c;
use esp32_cam_traits::{
    CameraSensor, Framesize, PixelFormat, Resolution, SensorInfo, SensorKind,
};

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
    sccb::write_reg(i2c, I2C_ADDR, regs::REG_BANK_SEL, regs::BANK_SENSOR)?;
    let pid_h = sccb::read_reg(i2c, I2C_ADDR, regs::REG_SENSOR_PID)?;
    let pid_l = sccb::read_reg(i2c, I2C_ADDR, regs::REG_SENSOR_VER)?;
    let pid = ((pid_h as u16) << 8) | (pid_l as u16);
    Ok(pid == PRODUCT_ID)
}

/// OV2640 driver。持有 I2C 所有权。
pub struct Ov2640<I2C> {
    i2c: I2C,
    width: u16,
    height: u16,
    format: PixelFormat,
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
    /// 初始化未完成时调用了需要初始化的方法。
    NotInitialized,
}

impl<I2C> Ov2640<I2C> {
    /// 创建新实例。此时尚未做任何硬件交互，需要再调用 `init`。
    pub const fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            width: 0,
            height: 0,
            format: PixelFormat::Rgb565,
        }
    }

    /// 释放 I2C 所有权。
    pub fn release(self) -> I2C {
        self.i2c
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

    fn select_bank(&mut self, bank: u8) -> Result<(), Error<I2C::Error>> {
        self.write_reg(regs::REG_BANK_SEL, bank)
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
        // delegate 到自由函数，避免代码重复
        crate::probe(i2c)
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        // 1. 软复位
        self.select_bank(regs::BANK_SENSOR)?;
        self.write_reg(regs::REG_COM7, regs::COM7_SRST)?;

        // 2. 写入完整初始化寄存器表
        for &(reg, val) in init_table::DEFAULT_REGS {
            // 0xFF 表示 bank 切换（不是真寄存器）
            self.write_reg(reg, val)?;
        }

        // 3. 验证 PID（确保前面所有寄存器写入都生效了）
        self.select_bank(regs::BANK_SENSOR)?;
        let pid_h = self.read_reg(regs::REG_SENSOR_PID)?;
        let pid_l = self.read_reg(regs::REG_SENSOR_VER)?;
        let got = ((pid_h as u16) << 8) | (pid_l as u16);
        if got != PRODUCT_ID {
            return Err(Error::WrongSensor {
                expected: PRODUCT_ID,
                got,
            });
        }

        // 4. 默认配置：QVGA + RGB565
        self.width = 320;
        self.height = 240;
        self.format = PixelFormat::Rgb565;
        Ok(())
    }

    fn set_framesize(&mut self, fs: Framesize) -> Result<Framesize, Self::Error> {
        let actual = match fs {
            Framesize::QXGA | Framesize::QSXGA => return Err(Error::UnsupportedResolution),
            other => other,
        };
        let regs = init_table::framesize_regs(actual);
        for &(reg, val) in regs {
            self.write_reg(reg, val)?;
        }
        let (w, h) = actual.dims();
        self.width = w;
        self.height = h;
        Ok(actual)
    }

    fn set_format(&mut self, fmt: PixelFormat) -> Result<(), Self::Error> {
        match fmt {
            PixelFormat::Raw10 => return Err(Error::UnsupportedFormat),
            _ => {}
        }
        let regs = init_table::format_regs(fmt);
        for &(reg, val) in regs {
            self.write_reg(reg, val)?;
        }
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
        self.write_reg(regs::REG_COM7, regs::COM7_SRST)?;
        Ok(())
    }
}
