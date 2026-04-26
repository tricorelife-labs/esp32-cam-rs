//! ESP32-S3 摄像头采集主 crate。
//!
//! 提供 `Camera<S>` 高级封装：把 `CameraSensor` 实现 + LCD_CAM 外设 + GDMA + PSRAM
//! 帧缓冲组合在一起，对用户暴露简单的 `capture()` API。
//!
//! # 架构
//!
//! ```text
//! User code
//!    │
//!    ▼
//! Camera<S>          ← 本 crate
//!  ├── Sensor: S     ← 来自 esp32-cam-ov2640 / ov5640 / ...
//!  ├── XCLK 时钟生成 ← LEDC
//!  ├── LCD_CAM 外设  ← esp-hal::lcd_cam
//!  ├── GDMA 链路     ← esp-hal::dma
//!  └── PSRAM 帧缓冲   ← esp-alloc
//! ```

#![no_std]

// 协议层（不依赖 esp-hal，host 测试可用）
pub mod vcam;

// 已知开发板的引脚配置常量
pub mod boards;

#[cfg(feature = "esp32s3")]
mod camera;
#[cfg(feature = "esp32s3")]
mod psram_alloc;
#[cfg(feature = "esp32s3")]
mod xclk;

#[cfg(feature = "esp32s3")]
pub use camera::{Camera, CameraConfig, Error};

#[cfg(feature = "esp32s3")]
pub use xclk::XclkConfig;

// 重导出 traits crate 的核心类型，方便用户单一 import
pub use esp32_cam_traits::{
    CameraSensor, Framesize, PixelFormat, Resolution, SensorInfo, SensorKind,
};
