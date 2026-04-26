//! # M0 — 板载 LED 闪烁
//!
//! 验证工具链 + 烧录 + 串口完整工作。这是所有后续步骤的前提。
//!
//! ## 验证通过标准
//!
//! - 板载 LED（GPIO 48 神光，ESP32-S3-DevKitC）以 1 Hz 闪烁
//! - 串口输出 `[INFO] Hello ESP32-S3` 一次

#![no_std]
#![no_main]

// TODO(M0): 取消注释填入真实代码
// use esp_backtrace as _;
// use esp_hal::{delay::Delay, gpio::{Level, Output, OutputConfig}, main};
// use esp_println::println;
//
// #[main]
// fn main() -> ! {
//     let p = esp_hal::init(esp_hal::Config::default());
//     let mut led = Output::new(p.GPIO48, Level::Low, OutputConfig::default());
//     let delay = Delay::new();
//     println!("[INFO] Hello ESP32-S3");
//     loop {
//         led.toggle();
//         delay.delay_millis(500);
//     }
// }

fn main() {}
