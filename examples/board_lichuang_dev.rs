//! # 小智 `lichuang-dev` —— 立创实战派 ESP32-S3 开发板
//!
//! 立创商城销售的"立创·实战派"开发板，集成 OV2640。
//! **引脚布局与 ESP32-S3-EYE 完全不同**，注意不要混淆。
//!
//! ## 引脚配置
//!
//! ```text
//! D0=GPIO16  D1=GPIO18  D2=GPIO8   D3=GPIO17
//! D4=GPIO15  D5=GPIO6   D6=GPIO4   D7=GPIO9
//! XCLK=GPIO5 (24MHz!)   PCLK=GPIO7
//! VSYNC=GPIO3           HREF=GPIO46
//! SDA=GPIO1             SCL=GPIO2
//! ```
//!
//! ⚠️ **XCLK = 24MHz，与小智多数 20MHz 的板子不同**。
//! 这反而是 OV2640 寄存器表理想频率。
//!
//! ## 购买
//!
//! 立创商城搜 "立创实战派 ESP32-S3"，约 ¥150。
//!
//! ## 用法
//!
//! ```ignore
//! use esp32_cam::boards::LICHUANG_DEV;
//! let pins = LICHUANG_DEV;
//! // pins.xclk_hz == 24_000_000
//! ```

#![no_std]
#![no_main]

// const PINS: esp32_cam::boards::BoardPins = esp32_cam::boards::LICHUANG_DEV;

fn main() {}
