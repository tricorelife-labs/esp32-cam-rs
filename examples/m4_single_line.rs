//! # M4 — LCD_CAM 单行采集
//!
//! ## 验证目标
//!
//! 用 LCD_CAM + DMA 触发模式，抓**一整行**像素数据（320 像素 × 2 字节 = 640 字节）。
//! 这是验证 ESP32-S3 LCD_CAM 外设能正确接收 DVP 时序的关键步骤。
//!
//! ## 验证通过标准
//!
//! - 拍**白墙**：buf 中所有字节接近 0xFF
//! - 拍**黑布**：buf 中所有字节接近 0x00
//! - 拍**有图案的物体**：buf 中字节有明显变化
//!
//! 关键断言：
//! ```rust
//! assert!(buf.iter().any(|&b| b != 0));
//! assert!(buf.iter().any(|&b| b != 0xFF));
//! ```
//!
//! ## 这一步过了，M5 的"整帧采集"只是 M4 的扩展
//!
//! 单行 → 整帧仅多了 DMA 描述符链 + ping-pong 缓冲管理。
//! 时序、引脚、外设全部已验证。

#![no_std]
#![no_main]

// TODO(M4): 关键 esp-hal API:
//
// use esp_hal::lcd_cam::cam::{Cam, CamConfig};
// use esp_hal::dma::Dma;
//
// let cam = Cam::new(peripherals.LCD_CAM, /* ... */);
// let mut buf = [0u8; 640];
// cam.read_dma(&mut buf, /* trigger: HREF rising edge */).await?;
//
// // 校验数据
// let max = buf.iter().max().unwrap();
// let min = buf.iter().min().unwrap();
// println!("[INFO] line captured: min={}, max={}", min, max);

fn main() {}
