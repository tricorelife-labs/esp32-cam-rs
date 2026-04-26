# esp32-cam-rs

[![CI](https://github.com/tricorelife-labs/esp32-cam-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tricorelife-labs/esp32-cam-rs/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Status: WIP](https://img.shields.io/badge/Status-WIP-orange.svg)](#status)

> 纯 Rust + `no_std` + `esp-hal` 的 ESP32-S3 摄像头驱动框架，支持多种主流 CMOS 传感器。

## 特性

- **纯 Rust**：无 C FFI，不依赖 ESP-IDF / `esp32-camera` C 库
- **`no_std`**：直接基于 `esp-hal`，可与 Embassy 异步框架配合
- **多传感器支持**：通过 `CameraSensor` trait 抽象，加新传感器只写一个 driver crate
- **DVP 接口**：使用 ESP32-S3 的 LCD_CAM 外设 + GDMA 实现高效采集
- **PSRAM 帧缓冲**：自动分配 / 双缓冲 ping-pong

## 支持矩阵

| 传感器 | 厂商 | 状态 | 最大分辨率 | 硬件 JPEG |
|--------|------|------|-----------|----------|
| OV2640 | OmniVision | 🚧 开发中 (P1) | UXGA 1600×1200 | ✅ |
| OV5640 | OmniVision | ⏳ 计划中 (P2) | QSXGA 2592×1944 | ✅ |
| OV7670 | OmniVision | ⏳ 计划中 (P3) | VGA 640×480 | ❌ |
| GC0308 | GalaxyCore | ⏳ 计划中 (P4) | VGA 640×480 | ❌ |
| GC2145 | GalaxyCore | ⏳ 计划中 (P5) | UXGA 1600×1200 | ❌ |
| NT99141 | Novatek | ⏳ 计划中 (P6) | HD 1280×720 | ❌ |

## 硬件要求

- **MCU**：ESP32-S3（必须，因为依赖 LCD_CAM 外设）
- **PSRAM**：≥ 2 MB（推荐 8 MB）— 任何带 `R2`/`R8`/`R16` 后缀的模块均可

## 兼容硬件（直接验证目标）

esp32-cam-rs 把 [小智 (xiaozhi-esp32)](https://github.com/78/xiaozhi-esp32) 项目的
**全部 9 块带摄像头开发板**作为首要验证目标 —— 这些板子已把 OV2640
焊好，引脚配置在 `boards.rs` 模块全部预定义。详见 [docs/XIAOZHI_BOARDS.md](docs/XIAOZHI_BOARDS.md)。

| 板子 | 摄像头 | 推荐度 |
|------|--------|--------|
| ESP32-S3-EYE / bread-compact-wifi-s3cam / kevin-sp-v3/v4-dev | OV2640 | ⭐⭐⭐ 共享标准引脚布局 |
| df-s3-ai-cam（DFRobot 成品 ¥200）| OV2640 | ⭐⭐⭐ 即买即用 |
| lichuang-dev（立创 ¥150）| OV2640 | ⭐⭐⭐ 国内常见 |
| atoms3r-cam-m12-echo-base（M5Stack）| M12 镜头 | ⭐⭐ |
| esp32s3-korvo2-v3（Espressif 官方）| OV2640 | ⭐⭐⭐ |
| m5stack-core-s3 | OV3660 | ⭐⭐ |
| waveshare-s3-audio-board | 外接 | ⭐⭐ |

## 快速开始

```rust
use esp32_cam::{Camera, CameraConfig};
use esp32_cam_ov2640::Ov2640;
use esp32_cam_traits::{Framesize, PixelFormat};

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let i2c = /* init I2C */;

    let sensor = Ov2640::new();
    let mut cam = Camera::new(peripherals.LCD_CAM, sensor, i2c)
        .with_framesize(Framesize::QVGA)
        .with_format(PixelFormat::Jpeg)
        .build()
        .unwrap();

    let mut buf = [0u8; 32 * 1024];
    loop {
        let frame = cam.capture(&mut buf).await.unwrap();
        // frame 是 JPEG 字节流，通过 WiFi 推流即可
    }
}
```

## 项目结构

```
esp32-cam-rs/
├── crates/
│   ├── esp32-cam-traits/      # 公共 trait 定义 (CameraSensor, PixelFormat...)
│   ├── esp32-cam/             # 主 crate (LCD_CAM + DMA + XCLK)
│   ├── esp32-cam-ov2640/      # OV2640 driver
│   ├── esp32-cam-ov5640/      # OV5640 driver
│   ├── esp32-cam-ov7670/      # OV7670 driver
│   ├── esp32-cam-gc0308/      # GC0308 driver
│   └── esp32-cam-detect/      # 自动检测
├── examples/                  # M0-M6 验证 demo
├── tools/                     # PC 端辅助工具 (帧 dump 转 PNG 等)
└── docs/                      # 架构、加新传感器指南、引脚映射
```

## 验证里程碑（M0-M6）

| 里程碑 | 内容 | example |
|--------|------|---------|
| M0 | 工具链 + 板载 LED 闪烁 | `m0_blink.rs` |
| M1 | I²C/SCCB 探测传感器 PID | `m1_probe_sensor.rs` |
| M2 | XCLK 24MHz 时钟输出 | `m2_xclk_only.rs` |
| M3 | 寄存器初始化 + VSYNC/HREF/PCLK 验证 | `m3_init_and_check.rs` |
| M4 | LCD_CAM 单行采集 | `m4_single_line.rs` |
| M5 | 整帧 QVGA → UART → PC 端还原 PNG | `m5_qvga_to_uart.rs` |
| M6 | JPEG + WiFi 推流（VCAM 协议） | `m6_jpeg_wifi_stream.rs` |

详见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

## 添加新传感器

参考 [docs/ADDING_NEW_SENSOR.md](docs/ADDING_NEW_SENSOR.md)。简而言之：

1. 拷贝 `crates/esp32-cam-ov2640/` 为模板
2. 替换寄存器表 (`init_table.rs`) 和 PID 常量
3. 实现 `CameraSensor` trait（6 个必须方法）
4. 加 example，跑通 M5

## 许可

- 本项目源码：双许可 MIT / Apache-2.0
- 寄存器初始化序列：取自 [espressif/esp32-camera](https://github.com/espressif/esp32-camera)（Apache-2.0），保留原版权声明

## 状态

⚠️ **Pre-alpha** — 当前阶段（2026-Q2）正在搭建框架，硬件验证中。
