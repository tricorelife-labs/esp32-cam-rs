//! # M1 — I²C/SCCB 探测摄像头传感器
//!
//! ## 验证目标
//!
//! 证明 MCU 能与摄像头 SCCB 总线通信，并正确识别传感器型号。
//!
//! ## 验证通过标准
//!
//! 串口输出包含：
//! ```text
//! [INFO] I2C scan: device found at 0x30
//! [INFO] Detected: OV2640
//! [INFO] PID = 0x2642 (expected 0x2642)
//! ```
//!
//! ## 失败排查
//!
//! - 找不到设备 → 检查 SDA/SCL 接线、上拉电阻、3.3V 供电
//! - 找到设备但 PID 不对 → 电源不稳，或焊点虚（用 LA 看波形）
//! - I2C 卡死 → 山寨模块可能不支持 restart，改用 `read_reg_split`
//!
//! ## 硬件接线（最小集，仅 M1 阶段）
//!
//! ```text
//! ESP32-S3 GPIO 4  ── OV2640 SDA (SIOD)
//! ESP32-S3 GPIO 5  ── OV2640 SCL (SIOC)
//! ESP32-S3 3.3V    ── OV2640 VCC, PWDN(low)
//! ESP32-S3 GND     ── OV2640 GND
//! ```
//!
//! 注意：M1 阶段 **不需要**接 XCLK / D0-D7 / VSYNC，只验证 SCCB。
//! 但部分 OV2640 模块在没有 XCLK 时无法响应 SCCB —— 此时跳到 M2 同时跑。

#![no_std]
#![no_main]

// TODO(M1): 取消注释并填入 esp-hal init + I2C 配置后即可运行
//
// use esp_backtrace as _;
// use esp_hal::{
//     clock::CpuClock,
//     i2c::master::{Config as I2cConfig, I2c},
//     main,
// };
// use esp_println::println;
// use esp32_cam_detect::{detect, Detected};
//
// #[main]
// fn main() -> ! {
//     let peripherals = esp_hal::init(esp_hal::Config::default()
//         .with_cpu_clock(CpuClock::max()));
//
//     let mut i2c = I2c::new(
//         peripherals.I2C0,
//         I2cConfig::default().with_frequency(100u32.kHz()),
//     )
//     .unwrap()
//     .with_sda(peripherals.GPIO4)
//     .with_scl(peripherals.GPIO5);
//
//     println!("=== M1: Sensor Probe ===");
//
//     // 1. 扫描 I2C 总线 0x00..=0x7F
//     for addr in 0x00..=0x7F_u8 {
//         if i2c.write(addr, &[]).is_ok() {
//             println!("[INFO] I2C scan: device found at 0x{:02X}", addr);
//         }
//     }
//
//     // 2. 自动检测传感器型号
//     match detect(&mut i2c) {
//         Ok(Detected::Ov2640) => println!("[INFO] Detected: OV2640"),
//         Ok(Detected::None)   => println!("[ERROR] No known sensor detected"),
//         Ok(other) => println!("[INFO] Detected: {:?}", other),
//         Err(e)    => println!("[ERROR] I2C error: {:?}", e),
//     }
//
//     loop {
//         // 持续运行，方便用串口查看
//     }
// }
//
// 占位以让 cargo check 通过：
fn main() {}
