//! # 小智 `atoms3r-cam-m12-echo-base` —— M5Stack AtomS3R + Cam M12 + Echo Base
//!
//! M5Stack 三件套：AtomS3R 主机 + M12 镜头模块 + Echo Base 麦克风扩展。
//! 价格相对高（~¥400），但即插即用，适合演示用。
//!
//! ## 引脚配置
//!
//! ```text
//! D0=GPIO3   D1=GPIO42  D2=GPIO46  D3=GPIO48
//! D4=GPIO4   D5=GPIO17  D6=GPIO11  D7=GPIO13
//! XCLK=GPIO21 (20MHz)   PCLK=GPIO40
//! VSYNC=GPIO10          HREF=GPIO14
//! SDA=GPIO12            SCL=GPIO9
//! ```
//!
//! ## 用法
//!
//! ```ignore
//! use esp32_cam::boards::ATOMS3R_CAM;
//! let pins = ATOMS3R_CAM;
//! ```

#![no_std]
#![no_main]

// const PINS: esp32_cam::boards::BoardPins = esp32_cam::boards::ATOMS3R_CAM;

fn main() {}
