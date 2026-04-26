//! 公共 trait 与类型定义，供所有 esp32-cam-rs driver crate 实现。
//!
//! 详见 [`CameraSensor`] trait。
//!
//! ```ignore
//! use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat};
//! ```

#![no_std]

mod format;
mod resolution;
mod sensor;

pub use format::PixelFormat;
pub use resolution::{Framesize, Resolution};
pub use sensor::{CameraSensor, SensorInfo, SensorKind};
