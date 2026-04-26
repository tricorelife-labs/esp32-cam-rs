use embedded_hal::i2c::I2c;

use crate::{Framesize, PixelFormat, Resolution};

/// 已知传感器的 enum tag。供 `esp32-cam-detect` 在自动检测时使用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SensorKind {
    Ov2640,
    Ov5640,
    Ov7670,
    Ov3660,
    Gc0308,
    Gc2145,
    Nt99141,
}

/// 传感器静态信息（不需要硬件交互即可获取）。
#[derive(Clone, Copy, Debug)]
pub struct SensorInfo {
    pub kind: SensorKind,
    pub name: &'static str,
    pub vendor: &'static str,
    pub max_framesize: Framesize,
    pub i2c_address: u8, // 7-bit
    pub pid: u16,
    pub supports_jpeg_hw: bool,
}

/// 摄像头传感器统一抽象。
///
/// # 所有权模型
///
/// 具体 driver（如 `Ov2640<I2C>`）**持有** I2C 所有权。这样：
/// - 关联 `Error` 类型可以干净地包含 I2C 错误，不需要 GAT
/// - 驱动调用更简洁：`cam.set_framesize(fs)` 而非 `cam.set_framesize(&mut i2c, fs)`
/// - 多设备共享 I2C 时，使用 [`embedded-hal-bus`](https://docs.rs/embedded-hal-bus) 的
///   `RefCellDevice` / `MutexDevice`，让多个驱动各自持有一个"逻辑 I2C 设备"
///
/// # 探测除外
///
/// `probe` 是唯一例外：它是关联函数，接收原始 I2C 引用 —— 因为自动检测时
/// 还没构造 driver，必须直接询问总线上的设备。
pub trait CameraSensor {
    /// 驱动专属错误类型。通常包装底层 I2C 错误 + 驱动逻辑错误。
    type Error: core::fmt::Debug;

    // ─────── 静态 / 探测 ───────

    fn info(&self) -> SensorInfo;

    /// 给定一条 I2C 总线，问"你是这个型号吗？"
    /// 通过读 PID 寄存器实现。
    fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error>
    where
        Self: Sized;

    // ─────── 必须实现的核心方法 ───────

    /// 写入完整初始化序列。完成后 VSYNC/HREF/PCLK 应当开始正常输出。
    fn init(&mut self) -> Result<(), Self::Error>;

    fn set_framesize(&mut self, fs: Framesize) -> Result<Framesize, Self::Error>;

    fn set_format(&mut self, fmt: PixelFormat) -> Result<(), Self::Error>;

    fn current_resolution(&self) -> Resolution;

    fn current_bytes_per_pixel(&self) -> u8;

    // ─────── 可选方法（默认空实现）───────

    fn set_flip(&mut self, _horizontal: bool, _vertical: bool) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_brightness(&mut self, _value: i8) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_contrast(&mut self, _value: i8) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_saturation(&mut self, _value: i8) -> Result<(), Self::Error> {
        Ok(())
    }

    fn soft_reset(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_power_down(&mut self, _powered_down: bool) -> Result<(), Self::Error> {
        Ok(())
    }
}
