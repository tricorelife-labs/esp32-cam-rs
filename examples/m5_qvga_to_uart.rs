//! # M5 — 整帧 QVGA 抓取，UART 传回 PC，还原 PNG
//!
//! ## 验证目标
//!
//! 完整证明：摄像头 → DVP 时序 → LCD_CAM 外设 → DMA → PSRAM → UART → PC
//! 整条链路工作。这是项目最重要的成就点。
//!
//! ## 验证通过标准
//!
//! 1. 串口持续输出 base64 编码的帧数据
//! 2. PC 端 `python3 tools/dump_to_png.py` 还原出可识别的 PNG
//! 3. 用相机对自己 / 显示器，能看清轮廓
//!
//! ## 帧大小
//!
//! - QVGA RGB565 = 320 × 240 × 2 = 153,600 字节 ≈ 150 KB
//! - 通过 921600 baud UART 传输 ≈ 1.7 秒（可接受）
//!
//! ## 接线（完整接线，所有信号都需要）
//!
//! 见 `docs/PIN_MAPPING.md`。

#![no_std]
#![no_main]

// TODO(M5): 完整实现需要 esp32-cam crate 的 Camera 实现 capture()
//
// use esp_backtrace as _;
// use esp_hal::{prelude::*, i2c::master::I2c};
// use esp_println::println;
// use esp32_cam::{Camera, CameraConfig};
// use esp32_cam_ov2640::Ov2640;
// use esp32_cam_traits::{Framesize, PixelFormat};
//
// #[esp_hal::main]
// fn main() -> ! {
//     let peripherals = esp_hal::init(esp_hal::Config::default());
//     let i2c = /* init I2C */;
//
//     let sensor = Ov2640::new(i2c);
//     let mut cam = Camera::new(sensor);
//     cam.init().unwrap();
//     cam.set_framesize(Framesize::QVGA).unwrap();
//     cam.set_format(PixelFormat::Rgb565).unwrap();
//
//     println!("[INFO] Capturing QVGA RGB565 frame...");
//
//     loop {
//         let frame = cam.capture().unwrap();
//         println!("[INFO] Frame captured: {} bytes", frame.len());
//
//         // 通过 UART 传回 base64 数据
//         println!("---FRAME-BEGIN---");
//         dump_base64(frame);
//         println!("---FRAME-END---");
//
//         // 等 5 秒避免占用串口
//         embassy_time::Timer::after(embassy_time::Duration::from_secs(5)).await;
//     }
// }
//
// fn dump_base64(data: &[u8]) {
//     // 标准 base64 编码，每 76 字符一行
//     // 实现略
// }

fn main() {}
