//! # auto_detect — 跨传感器自动识别 demo
//!
//! 演示 `esp32-cam-detect` 的使用：不知道接的是什么传感器时，自动探测。
//!
//! ## 验证目标
//!
//! 同一份代码，接 OV2640 / OV5640 / OV7670 / GC0308 任一传感器都能自动识别。
//! 这是 trait 抽象层正确的最终证明。
//!
//! ## 验证方式
//!
//! 1. 接 OV2640 → 串口输出 "Detected: OV2640"
//! 2. 换 OV7670 → 串口输出 "Detected: OV7670"
//! 3. 换 GC0308 → 串口输出 "Detected: Gc0308"

#![no_std]
#![no_main]

// TODO: 这个 example 需要等 4 个 driver 都至少实现 probe 后启用
//
// use esp32_cam_detect::{detect, Detected};
//
// #[esp_hal::main]
// fn main() -> ! {
//     // ... I2C 初始化 ...
//
//     match detect(&mut i2c) {
//         Ok(Detected::Ov2640) => println!("Detected: OV2640 (OmniVision 2MP)"),
//         Ok(Detected::Ov5640) => println!("Detected: OV5640 (OmniVision 5MP w/ AF)"),
//         Ok(Detected::Ov7670) => println!("Detected: OV7670 (OmniVision VGA)"),
//         Ok(Detected::Gc0308) => println!("Detected: GC0308 (GalaxyCore VGA)"),
//         Ok(Detected::None)   => println!("No known camera detected"),
//         Err(e) => println!("I2C error: {:?}", e),
//     }
//
//     loop {}
// }

fn main() {}
