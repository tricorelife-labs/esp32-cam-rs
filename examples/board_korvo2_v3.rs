//! # 小智 `esp32s3-korvo2-v3` —— Espressif 官方 Korvo2 v3
//!
//! 乐鑫官方音频开发板，ESP32-S3 + OV2640 摄像头扩展 + 双麦克风阵列。
//! 适合验证语音 + 视觉一体化场景。
//!
//! ## 引脚配置
//!
//! ```text
//! D0=GPIO13  D1=GPIO47  D2=GPIO14  D3=GPIO3
//! D4=GPIO12  D5=GPIO42  D6=GPIO41  D7=GPIO39
//! XCLK=GPIO40 (20MHz)   PCLK=GPIO11
//! VSYNC=GPIO21          HREF=GPIO38
//! SDA=GPIO17            SCL=GPIO18
//! ```
//!
//! ## 用法
//!
//! ```ignore
//! use esp32_cam::boards::ESP32S3_KORVO2_V3;
//! let pins = ESP32S3_KORVO2_V3;
//! ```

#![no_std]
#![no_main]

// const PINS: esp32_cam::boards::BoardPins = esp32_cam::boards::ESP32S3_KORVO2_V3;

fn main() {}
