//! 自动检测 I²C 总线上接的是哪种摄像头传感器。
//!
//! 通过依次调用每个 driver crate 暴露的自由 `probe` 函数，第一个返回
//! `Ok(true)` 即为命中。
//!
//! # 用法
//!
//! ```ignore
//! use esp32_cam_detect::{detect, Detected};
//!
//! match detect(&mut i2c)? {
//!     Detected::Ov2640 => println!("找到 OV2640"),
//!     Detected::Ov5640 => println!("找到 OV5640"),
//!     Detected::None    => println!("未找到任何已知传感器"),
//!     _ => {}
//! }
//! ```
//!
//! 用 feature flags 控制要检测哪些型号，避免引入不需要的 driver。

#![no_std]

use embedded_hal::i2c::I2c;

/// 检测结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Detected {
    None,
    #[cfg(feature = "ov2640")]
    Ov2640,
    #[cfg(feature = "ov5640")]
    Ov5640,
    #[cfg(feature = "ov7670")]
    Ov7670,
    #[cfg(feature = "gc0308")]
    Gc0308,
}

/// 探测顺序：OmniVision 先（地址 0x30 / 0x3C），GalaxyCore 后（地址 0x21）。
///
/// 不同传感器的 I²C 地址不同，所以探测过程是「向各自地址写一次 + 读 PID」，
/// 失败的会得到 NACK（在 I²C 错误里反映）—— 这里我们 **吞掉错误**，
/// 当作"不是这个型号"处理，继续尝试下一个。
pub fn detect<I: I2c>(i2c: &mut I) -> Result<Detected, I::Error> {
    #[cfg(feature = "ov2640")]
    if probe_silent(|| esp32_cam_ov2640::probe(i2c)) {
        return Ok(Detected::Ov2640);
    }

    #[cfg(feature = "ov5640")]
    if probe_silent(|| esp32_cam_ov5640::probe(i2c)) {
        return Ok(Detected::Ov5640);
    }

    #[cfg(feature = "ov7670")]
    if probe_silent(|| esp32_cam_ov7670::probe(i2c)) {
        return Ok(Detected::Ov7670);
    }

    #[cfg(feature = "gc0308")]
    if probe_silent(|| esp32_cam_gc0308::probe(i2c)) {
        return Ok(Detected::Gc0308);
    }

    Ok(Detected::None)
}

/// 把 I²C 错误（NACK）当成"不是这个型号"处理。
#[allow(dead_code)]
fn probe_silent<F, E>(f: F) -> bool
where
    F: FnOnce() -> Result<bool, E>,
{
    f().unwrap_or(false)
}
