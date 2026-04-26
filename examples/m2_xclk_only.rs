//! # M2 — XCLK 24MHz 时钟输出
//!
//! ## 验证目标
//!
//! 用 LEDC 在 GPIO 15 输出 24MHz 50% 占空比方波，给摄像头供主时钟。
//!
//! ## 验证通过标准（必须用逻辑分析仪 / 示波器）
//!
//! - GPIO 15 频率：24.00 MHz ± 1%
//! - 占空比：50% ± 2%
//! - 幅值：0–3.3V
//!
//! ## Fallback 验证（无示波器）
//!
//! 接上 OV2640 的 XCLK 引脚后，重跑 M1。如果 SCCB 在没接 XCLK 时不响应，
//! 而接上后能读到 PID，则说明 XCLK 工作正常。
//!
//! ## ESP32-S3 LEDC 配置要点
//!
//! - 时钟源：APB_CLK (80MHz)
//! - 频率 24MHz = 80MHz / 3.33 → 实际可达 24MHz
//! - duty_resolution 选 1-bit（24MHz 时分辨率有限）

#![no_std]
#![no_main]

// TODO(M2): 实现 LEDC 配置。esp-hal 1.0 的 LEDC API:
//
// use esp_backtrace as _;
// use esp_hal::{
//     ledc::{
//         channel::{self, ChannelIFace, Number},
//         timer::{self, TimerIFace},
//         HighSpeed, Ledc,
//     },
//     peripherals::GPIO15,
//     time::Rate,
// };
// use esp_println::println;
//
// #[esp_hal::main]
// fn main() -> ! {
//     let peripherals = esp_hal::init(esp_hal::Config::default());
//     let ledc = Ledc::new(peripherals.LEDC);
//     let mut timer = ledc.timer::<HighSpeed>(timer::Number::Timer0);
//     timer.configure(timer::config::Config {
//         duty: timer::config::Duty::Duty1Bit,
//         clock_source: timer::HSClockSource::APBClk,
//         frequency: Rate::from_mhz(24),
//     }).unwrap();
//
//     let mut channel = ledc.channel::<HighSpeed, _>(Number::Channel0, peripherals.GPIO15);
//     channel.configure(channel::config::Config {
//         timer: &timer,
//         duty_pct: 50,
//         pin_config: channel::config::PinConfig::PushPull,
//     }).unwrap();
//
//     println!("[INFO] XCLK 24MHz running on GPIO 15");
//     println!("[INFO] Use logic analyzer to verify frequency = 24.0 MHz");
//
//     loop {}
// }

fn main() {}
