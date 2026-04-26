//! 高级 `Camera` 封装。
//!
//! ⚠️ **状态**：当前版本是骨架，`capture` 方法返回 `NotYetImplemented`。
//! 完整实现需要等 M4-M5 阶段验证 LCD_CAM + DMA 时序后填入。

use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat};

/// `Camera` 顶层错误。
#[derive(Debug)]
pub enum Error<SensorErr: core::fmt::Debug> {
    Sensor(SensorErr),
    /// LCD_CAM 外设错误。
    LcdCam(&'static str),
    /// DMA 错误。
    Dma(&'static str),
    /// PSRAM 分配失败。
    Alloc,
    /// 当前阶段尚未实现的功能。
    NotYetImplemented,
}

/// `Camera` 构造配置。
#[derive(Clone, Copy, Debug)]
pub struct CameraConfig {
    pub xclk_hz: u32,           // XCLK 频率，默认 24_000_000
    pub framesize: Framesize,   // 默认分辨率
    pub format: PixelFormat,    // 默认输出格式
    pub use_psram: bool,        // 帧缓冲是否分配在 PSRAM
    pub double_buffer: bool,    // 是否启用 ping-pong 双缓冲
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            xclk_hz: 24_000_000,
            framesize: Framesize::QVGA,
            format: PixelFormat::Rgb565,
            use_psram: true,
            double_buffer: true,
        }
    }
}

/// 高级摄像头封装 —— 用户只需与这个结构交互。
///
/// 泛型 `S` 是任何实现了 `CameraSensor` 的传感器驱动（OV2640 / OV5640 / ...）。
pub struct Camera<S: CameraSensor> {
    sensor: S,
    config: CameraConfig,
    width: u16,
    height: u16,
    // TODO(M4-M5): 添加 LCD_CAM 外设、DMA 通道、帧缓冲指针字段
}

impl<S: CameraSensor> Camera<S> {
    /// 用默认配置构造。
    pub fn new(sensor: S) -> Self {
        Self {
            sensor,
            config: CameraConfig::default(),
            width: 0,
            height: 0,
        }
    }

    /// 用自定义配置构造。
    pub fn with_config(sensor: S, config: CameraConfig) -> Self {
        Self {
            sensor,
            config,
            width: 0,
            height: 0,
        }
    }

    /// 完整初始化：传感器 + XCLK + LCD_CAM + DMA。
    pub fn init(&mut self) -> Result<(), Error<S::Error>> {
        // 1. 启动 XCLK（向传感器供时钟）
        // TODO(M2): xclk::start(self.config.xclk_hz)?;

        // 2. 初始化传感器寄存器表
        self.sensor.init().map_err(Error::Sensor)?;

        // 3. 设置默认分辨率与格式
        let actual = self
            .sensor
            .set_framesize(self.config.framesize)
            .map_err(Error::Sensor)?;
        self.sensor
            .set_format(self.config.format)
            .map_err(Error::Sensor)?;
        let res = actual.dims();
        self.width = res.0;
        self.height = res.1;

        // 4. 初始化 LCD_CAM + DMA + 帧缓冲
        // TODO(M4): self.lcd_cam.configure(...)?;
        // TODO(M5): self.allocate_frame_buffers()?;

        Ok(())
    }

    /// 抓一帧到内部双缓冲，返回数据切片。
    ///
    /// 阻塞直到完整帧采集完成（VSYNC 上升沿）。
    pub fn capture(&mut self) -> Result<&[u8], Error<S::Error>> {
        // TODO(M5): 实现真正的 DMA 采集
        Err(Error::NotYetImplemented)
    }

    /// 抓一帧到用户提供的缓冲区。
    pub fn capture_to(&mut self, _buf: &mut [u8]) -> Result<usize, Error<S::Error>> {
        // TODO(M5): 实现
        Err(Error::NotYetImplemented)
    }

    /// 改变分辨率（运行时，无需重启）。
    pub fn set_framesize(&mut self, fs: Framesize) -> Result<(), Error<S::Error>> {
        let actual = self.sensor.set_framesize(fs).map_err(Error::Sensor)?;
        let (w, h) = actual.dims();
        self.width = w;
        self.height = h;
        // TODO(M5): 重新配置 DMA 描述符大小
        Ok(())
    }

    /// 改变像素格式（运行时）。
    pub fn set_format(&mut self, fmt: PixelFormat) -> Result<(), Error<S::Error>> {
        self.sensor.set_format(fmt).map_err(Error::Sensor)
    }

    /// 当前帧尺寸 (W, H)。
    pub fn dimensions(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    /// 取传感器引用（用于设置亮度/翻转等高级参数）。
    pub fn sensor_mut(&mut self) -> &mut S {
        &mut self.sensor
    }

    /// 释放所有权，返回内部传感器。
    pub fn release(self) -> S {
        self.sensor
    }
}
