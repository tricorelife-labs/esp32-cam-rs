# 添加新传感器指南

本文档描述如何为 esp32-cam-rs 添加一个新摄像头传感器的支持。
以"添加 OV3660"为例。

## 前置条件

### 必须收集的资料

- [ ] **Datasheet PDF**：通常 OmniVision/GalaxyCore 等官网或第三方 datasheet 站
- [ ] **官方初始化序列**：参考 [espressif/esp32-camera/sensors/](https://github.com/espressif/esp32-camera/tree/master/sensors)
- [ ] **I²C 地址**：7-bit 形式，例如 OmniVision 多数为 `0x30`，GalaxyCore 多为 `0x21`
- [ ] **PID 寄存器地址 + 期望值**：用于 `probe`
- [ ] **寄存器宽度**：8-bit（OV2640/OV7670/GC0308）还是 16-bit（OV5640/OV3660）

### 必须有的硬件

- 实物传感器模块（24-pin DVP 接口）
- ESP32-S3-EYE 或 ESP32-S3-DevKitC + OV2640 适配（可临时用相同接口测）
- 逻辑分析仪（强烈推荐）

## 步骤 1：拷贝 OV2640 模板

```bash
cp -r crates/esp32-cam-ov2640 crates/esp32-cam-ov3660
cd crates/esp32-cam-ov3660
```

修改 `Cargo.toml`：

```toml
[package]
name = "esp32-cam-ov3660"  # 改名
description = "Pure-Rust OV3660 camera sensor driver"
keywords = ["esp32", "camera", "ov3660", "sensor"]
```

## 步骤 2：实现 `probe` 自由函数

最小可验证单元 —— 可以单独做 M1 验证。

```rust
// src/lib.rs
pub const I2C_ADDR: u8 = 0x3C;
pub const PRODUCT_ID: u16 = 0x3660;

pub fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
    // OV3660 用 16-bit 寄存器地址
    let mut buf = [0u8; 1];
    i2c.write_read(I2C_ADDR, &[0x30, 0x0A], &mut buf)?;
    let pid_h = buf[0];
    i2c.write_read(I2C_ADDR, &[0x30, 0x0B], &mut buf)?;
    let pid_l = buf[0];
    Ok(((pid_h as u16) << 8 | pid_l as u16) == PRODUCT_ID)
}
```

**验证**：写一个 example 接 I2C，调 `probe(&mut i2c)`，期望返回 `Ok(true)`。

## 步骤 3：移植寄存器初始化序列

从上游 C 文件拷贝（**保留 Apache-2.0 版权声明**）：

```rust
// src/init_table.rs
//
// Initialization sequence adapted from espressif/esp32-camera (Apache-2.0).
// Original: https://github.com/espressif/esp32-camera/blob/master/sensors/ov3660.c
//
// Copyright 2010-2024 Espressif Systems (Shanghai) PTE LTD
// SPDX-License-Identifier: Apache-2.0

pub const DEFAULT_REGS: &[(u16, u8)] = &[  // 注意 OV3660 用 u16 寄存器地址
    (0x3008, 0x82),  // soft reset
    (0x3008, 0x42),  // wake
    // ... 完整序列
];
```

### 转换规则

C 代码：
```c
const sensor_reg_t regs[] = {
    {0x3008, 0x82},
    {SENSOR_END_REG, 0},
};
```

Rust：
```rust
pub const DEFAULT_REGS: &[(u16, u8)] = &[
    (0x3008, 0x82),
];  // 不需要 END marker，slice 长度自带
```

## 步骤 4：实现 `CameraSensor` trait

参考 `esp32-cam-ov2640/src/lib.rs`，6 个必须方法：

```rust
impl<I2C: I2c> CameraSensor for Ov3660<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    type Error = Error<I2C::Error>;

    fn info(&self) -> SensorInfo { /* 返回静态描述 */ }
    fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> { crate::probe(i2c) }
    fn init(&mut self) -> Result<(), Self::Error> { /* 写 DEFAULT_REGS */ }
    fn set_framesize(&mut self, fs: Framesize) -> Result<Framesize, Self::Error> { /* ... */ }
    fn set_format(&mut self, fmt: PixelFormat) -> Result<(), Self::Error> { /* ... */ }
    fn current_resolution(&self) -> Resolution { /* ... */ }
    fn current_bytes_per_pixel(&self) -> u8 { /* ... */ }
}
```

可选方法（`set_flip` / `set_brightness` 等）有默认空实现，**建议至少实现 `set_flip`**。

## 步骤 5：测试 — 跑通 M5

```bash
# 把 OV2640 example 复制为 OV3660 版本
cp examples/m5_qvga_to_uart.rs examples/m5_qvga_ov3660.rs
# 修改其中的 sensor 类型为 Ov3660
```

**验收标准**：
- [ ] `cargo build --release --target=xtensa-esp32s3-none-elf -p esp32-cam-rs --example m5_qvga_ov3660` 通过
- [ ] 烧录后串口输出 "Captured frame, size = ..."
- [ ] PC 端 `python3 tools/dump_to_png.py` 能还原出可识别的图像

## 步骤 6：注册到 detect crate

```toml
# crates/esp32-cam-detect/Cargo.toml
[dependencies]
esp32-cam-ov3660 = { path = "../esp32-cam-ov3660", version = "0.1", optional = true }

[features]
all = ["ov2640", "ov5640", "ov7670", "ov3660", "gc0308"]
ov3660 = ["dep:esp32-cam-ov3660"]
```

```rust
// crates/esp32-cam-detect/src/lib.rs
pub enum Detected {
    // ...
    #[cfg(feature = "ov3660")]
    Ov3660,
}

pub fn detect<I: I2c>(i2c: &mut I) -> Result<Detected, I::Error> {
    // ...
    #[cfg(feature = "ov3660")]
    if probe_silent(|| esp32_cam_ov3660::probe(i2c)) {
        return Ok(Detected::Ov3660);
    }
    // ...
}
```

## 步骤 7：注册到 workspace

```toml
# Cargo.toml (顶层)
[workspace]
members = [
    # ...
    "crates/esp32-cam-ov3660",
]
```

## 步骤 8：文档与 PR

- [ ] 在 `README.md` 的支持矩阵添加新行
- [ ] 在 `docs/PIN_MAPPING.md` 添加该传感器的引脚映射（如果与 OV2640 不同）
- [ ] 添加 `examples/sensor_ov3660_demo.rs` 示例
- [ ] 提 PR，附上：
  - M5 阶段抓到的实物图像（PNG，~10KB）
  - 使用的硬件型号 + 接线照片
  - cargo test 输出截图

## 检查表

提 PR 前自检：

- [ ] M1 probe 能在硬件上返回 `Ok(true)`
- [ ] M3 init 后逻辑分析仪看到 VSYNC 周期性下降
- [ ] M5 抓到的图像视觉上正确（颜色、形状）
- [ ] `cargo clippy -p esp32-cam-XXXX --no-deps` 无 warning
- [ ] `cargo test -p esp32-cam-XXXX` 通过（如果有单元测试）
- [ ] 拷贝的寄存器表保留了 Apache-2.0 版权声明
- [ ] CHANGELOG 已更新

## 常见陷阱

### 1. I²C 地址混淆

`embedded-hal` 用 7-bit 地址。如果 datasheet 写的是 8-bit 地址（如 `0x60` = 写, `0x61` = 读），
则 7-bit 地址 = `0x60 >> 1 = 0x30`。

### 2. SCCB vs I²C

某些早期传感器（OV7670 等）的 SCCB 不支持「重复起始（restart）」。
必须用 `write` + `stop` + `read` 两步。
ov2640/src/sccb.rs 提供了 `read_reg_split` 备用版本。

### 3. 16-bit 寄存器地址

OV5640/OV3660 等用 16-bit 寄存器地址。写法：

```rust
i2c.write(addr, &[reg_high, reg_low, val])
```

### 4. 寄存器表中的 0xFF

OV2640 等的 `0xFF` 是 bank 切换寄存器。
GC 系列的 `0xFE` 也类似。
**不要把它当成数据写入终止符！** 拷贝 C 代码时小心。

### 5. 帧率慢

最常见原因是 PCLK 分频配错。检查 `REG_CLKRC`（OmniVision）或对应寄存器。
逻辑分析仪量 PCLK 频率应当在 8–24MHz 范围。

## 参考实现

OV2640（最完整，作为模板）：[crates/esp32-cam-ov2640/](../crates/esp32-cam-ov2640/)
