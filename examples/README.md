# Examples — M0 ~ M6 验证里程碑

每个 example 对应一个独立可验证的里程碑。**严格按顺序运行 + 验证**，
每一步都能独立证明"某一层是通的"。

| 文件 | 里程碑 | 目标 | 硬件需求 | 验证方式 |
|------|-------|------|---------|---------|
| `m0_blink.rs` | M0 | 工具链 + 板载 LED 闪烁 | ESP32-S3 + USB | 肉眼 |
| `m1_probe_sensor.rs` | M1 | I²C/SCCB 探测传感器 | + OV2640 模块 | 串口输出 |
| `m2_xclk_only.rs` | M2 | XCLK 24MHz 时钟输出 | + 逻辑分析仪 | LA 量频率 |
| `m3_init_and_check.rs` | M3 | 寄存器初始化 + 验证 VSYNC | LA | LA 量 VSYNC |
| `m4_single_line.rs` | M4 | LCD_CAM 单行采集 | (硬件齐全) | 数据非全零 |
| `m5_qvga_to_uart.rs` | M5 | 整帧 QVGA → UART → PC | 高速 USB-UART | PC 端 PNG 还原 |
| `m6_jpeg_wifi_stream.rs` | M6 | JPEG + WiFi 推流 | 同 M5 | 浏览器看流 |
| `auto_detect.rs` | - | 跨传感器自动识别 | - | 串口输出型号 |

## 编译运行

```bash
# 编译特定 example
cargo build --release --target xtensa-esp32s3-none-elf -p esp32-cam --example m1_probe_sensor

# 烧录 + 监视串口
cargo espflash flash --release --target xtensa-esp32s3-none-elf \
    --example m1_probe_sensor --monitor
```

## 当前状态

⚠️ **所有 example 当前为占位状态** —— 完整实现需要：

1. ESP32-S3 硬件实物到货
2. esp-hal 1.0 LCD_CAM 模块的 API 验证
3. 寄存器表从 espressif/esp32-camera 迁移完成

每个 example 文件头部的 TODO 标记说明了缺失的部分。
