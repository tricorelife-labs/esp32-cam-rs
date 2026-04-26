//! # 小智 `bread-compact-wifi-s3cam` / ESP32-S3-EYE / Kevin SP V3/V4
//!
//! 这套引脚布局是 ESP32-S3 + OV2640 的**事实标准**，4 块板共享：
//! - bread-compact-wifi-s3cam（小智 DIY 面包板）
//! - ESP32-S3-EYE（Espressif 官方）
//! - kevin-sp-v3-dev / kevin-sp-v4-dev（Kevin SP 系列）
//!
//! ## 引脚配置
//!
//! ```text
//! D0=GPIO11  D1=GPIO9   D2=GPIO8   D3=GPIO10
//! D4=GPIO12  D5=GPIO18  D6=GPIO17  D7=GPIO16
//! XCLK=GPIO15 (20 或 24 MHz)   PCLK=GPIO13
//! VSYNC=GPIO6                  HREF=GPIO7
//! SDA=GPIO4 (SIOD)             SCL=GPIO5 (SIOC)
//! ```
//!
//! ## 用法（完整实现待 LCD_CAM 整合）
//!
//! ```ignore
//! use esp32_cam::boards::BREAD_COMPACT_WIFI_S3CAM;
//! use esp32_cam_ov2640::Ov2640;
//!
//! let pins = BREAD_COMPACT_WIFI_S3CAM;
//!
//! // 1. I2C @ pins.sda / pins.scl
//! // 2. XCLK LEDC @ pins.xclk, freq = pins.xclk_hz
//! // 3. LCD_CAM with data pins = pins.data_pins(), pclk/vsync/href...
//! // 4. let sensor = Ov2640::new(i2c);
//! // 5. sensor.init()?;
//! // 6. cam.capture()?;
//! ```
//!
//! 详见 [`docs/IMPLEMENTING_CAPTURE.md`](../docs/IMPLEMENTING_CAPTURE.md)。

#![no_std]
#![no_main]

// 导入本板的 pin config（编译期常量，零开销）
// const PINS: esp32_cam::boards::BoardPins = esp32_cam::boards::BREAD_COMPACT_WIFI_S3CAM;

fn main() {}
