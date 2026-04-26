# GPIO 引脚映射表

## ESP32-S3-EYE（推荐入门）

官方板，OV2640 已预先焊接，开箱即用。

| 摄像头信号 | ESP32-S3 GPIO | 备注 |
|-----------|---------------|------|
| **D0** (Y2)  | GPIO 11 | 8-bit 数据 LSB |
| **D1** (Y3)  | GPIO 9  | |
| **D2** (Y4)  | GPIO 8  | |
| **D3** (Y5)  | GPIO 10 | |
| **D4** (Y6)  | GPIO 12 | |
| **D5** (Y7)  | GPIO 18 | |
| **D6** (Y8)  | GPIO 17 | |
| **D7** (Y9)  | GPIO 16 | 8-bit 数据 MSB |
| **XCLK**     | GPIO 15 | LEDC 24MHz 输出 |
| **PCLK**     | GPIO 13 | 像素时钟（输入） |
| **VSYNC**    | GPIO 6  | 帧同步 |
| **HREF**     | GPIO 7  | 行同步 |
| **SDA** (SIOD) | GPIO 4 | SCCB 数据 |
| **SCL** (SIOC) | GPIO 5 | SCCB 时钟 |
| **PWDN**     | -1 (NC) | 未连接 |
| **RESET**    | -1 (NC) | 未连接 |

## ESP32-S3-DevKitC + OV2640 模块（自接线）

适用于 N8R8 / N16R8 等带 PSRAM 的 DevKit + AI-Thinker OV2640 模块。

```
                           OV2640 模块 (24-pin)
                          ┌──────────────────┐
ESP32-S3 GPIO 11  ────────┤ D0 (Y2)          │
ESP32-S3 GPIO 9   ────────┤ D1               │
ESP32-S3 GPIO 8   ────────┤ D2               │
ESP32-S3 GPIO 10  ────────┤ D3               │
ESP32-S3 GPIO 12  ────────┤ D4               │
ESP32-S3 GPIO 18  ────────┤ D5               │
ESP32-S3 GPIO 17  ────────┤ D6               │
ESP32-S3 GPIO 16  ────────┤ D7 (Y9)          │
                          │                  │
ESP32-S3 GPIO 15  ────────┤ XCLK             │
ESP32-S3 GPIO 13  ────────┤ PCLK             │
ESP32-S3 GPIO 6   ────────┤ VSYNC            │
ESP32-S3 GPIO 7   ────────┤ HREF             │
                          │                  │
ESP32-S3 GPIO 4   ────────┤ SIOD (SDA)       │
ESP32-S3 GPIO 5   ────────┤ SIOC (SCL)       │
                          │                  │
ESP32-S3 3.3V     ────────┤ VCC, PWDN(low)   │
ESP32-S3 GND      ────────┤ GND              │
                          └──────────────────┘
```

### 飞线注意事项

- **D0-D7、PCLK 长度匹配**：信号同步采集，长度差异 > 5cm 会导致采样错位
- **GND 线必须短粗**：DMA 高速采集时 GND 噪声放大成数据错误
- **3.3V 独立供电**：摄像头瞬时电流可达 150mA，建议接独立 LDO

## ESP32-CAM (AI-Thinker, 经典 ESP32 模块)

> ⚠️ **本驱动暂不支持** —— 经典 ESP32 没有 LCD_CAM 外设。
> 仅作引脚参考，实际需要 ESP32-S3 模块。

| 摄像头信号 | ESP32 GPIO |
|-----------|-----------|
| D0 | GPIO 5  |
| D1 | GPIO 18 |
| D2 | GPIO 19 |
| D3 | GPIO 21 |
| D4 | GPIO 36 |
| D5 | GPIO 39 |
| D6 | GPIO 34 |
| D7 | GPIO 35 |
| XCLK | GPIO 0 |
| PCLK | GPIO 22 |
| VSYNC | GPIO 25 |
| HREF | GPIO 23 |
| SDA | GPIO 26 |
| SCL | GPIO 27 |
| PWDN | GPIO 32 |
| Flash LED | GPIO 4 |

## 各传感器的 I²C 地址（速查）

| 传感器 | 7-bit 地址 | 8-bit 写 | 8-bit 读 | 寄存器宽度 |
|--------|-----------|---------|---------|----------|
| OV2640 | `0x30` | `0x60` | `0x61` | 8-bit |
| OV5640 | `0x3C` | `0x78` | `0x79` | **16-bit** |
| OV3660 | `0x3C` | `0x78` | `0x79` | **16-bit** |
| OV7670 | `0x21` | `0x42` | `0x43` | 8-bit |
| OV7725 | `0x21` | `0x42` | `0x43` | 8-bit |
| GC0308 | `0x21` | `0x42` | `0x43` | 8-bit |
| GC2145 | `0x3C` | `0x78` | `0x79` | 8-bit |
| NT99141 | `0x2A` | `0x54` | `0x55` | **16-bit** |

⚠️ OV7670 和 GC0308 共享地址 `0x21` —— auto-detect 通过读不同寄存器区分。

## XCLK 频率推荐

| 传感器 | 推荐 | 范围 | 备注 |
|--------|------|------|------|
| OV2640 | **24 MHz** | 6–48 MHz | 24MHz 性能/稳定性最佳 |
| OV5640 | **24 MHz** | 6–27 MHz | |
| OV7670 | **24 MHz** | 10–48 MHz | |
| GC0308 | **24 MHz** | 6–27 MHz | |

ESP32-S3 LEDC 用 80MHz APB 时钟 → 24MHz = 3 分频，简单整数。
