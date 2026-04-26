//! # 小智 `df-s3-ai-cam` —— DFRobot S3 AI Cam 成品板
//!
//! DFRobot 出品的成品板，ESP32-S3 + OV2640 + 麦克风 + 喇叭一体集成。
//! **国内最容易即买即用的小智带摄像头硬件**（约 ¥200）。
//!
//! ## 引脚配置
//!
//! ```text
//! D0=GPIO16 (Y2)   D1=GPIO18 (Y3)   D2=GPIO21 (Y4)   D3=GPIO17 (Y5)
//! D4=GPIO14 (Y6)   D5=GPIO7 (Y7)    D6=GPIO6 (Y8)    D7=GPIO4 (Y9)
//! XCLK=GPIO5 (20MHz)               PCLK=GPIO15
//! VSYNC=GPIO1                      HREF=GPIO2
//! SDA=GPIO8 (SIOD)                 SCL=GPIO9 (SIOC)
//! ```
//!
//! ## 购买
//!
//! DFRobot 官方店铺 / 淘宝搜 "DFRobot S3 AI Cam"。
//!
//! ## 用法
//!
//! ```ignore
//! use esp32_cam::boards::DF_S3_AI_CAM;
//! let pins = DF_S3_AI_CAM;
//! ```

#![no_std]
#![no_main]

// const PINS: esp32_cam::boards::BoardPins = esp32_cam::boards::DF_S3_AI_CAM;

fn main() {}
