# 贡献指南

感谢你愿意为 esp32-cam-rs 贡献！本文档列出了几种最常见的贡献场景及流程。

## 我可以贡献什么？

| 类型 | 难度 | 是否需要硬件 | 入口文档 |
|------|------|------------|---------|
| 新增传感器 driver | ⭐⭐⭐ | ✅ 是 | [docs/ADDING_NEW_SENSOR.md](docs/ADDING_NEW_SENSOR.md) |
| 完善 OV2640（位置数 / 测试覆盖） | ⭐⭐ | ✅ 是 | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| 实现 LCD_CAM/DMA（M4-M5）| ⭐⭐⭐⭐ | ✅ 是 | examples/m4_single_line.rs |
| 改进文档 / 翻译 | ⭐ | ❌ 否 | 任意 *.md |
| 增加单元测试 | ⭐⭐ | ❌ 否 | 已有测试在 traits/ovX/vcam |
| Bug 修复 | ⭐ ~ ⭐⭐⭐ | 视情况 | GitHub Issues |
| CI / Tooling | ⭐⭐ | ❌ 否 | .github/ |

## 开发环境

### Host 端（无硬件，能验证 trait + driver 逻辑）

```bash
# 标准 Rust toolchain 即可
rustup toolchain install stable
cargo test --workspace --exclude esp32-cam
cargo test -p esp32-cam --no-default-features --lib
cargo clippy --workspace -- -D warnings
cargo fmt --all -- --check
```

### Target 端（ESP32-S3 真实编译 + 烧录）

```bash
# 安装 Espressif Rust 工具链
cargo install espup --locked
espup install --targets esp32s3

# 加载环境
source ~/export-esp.sh

# 编译主 crate
cargo build -p esp32-cam --target xtensa-esp32s3-none-elf --features esp32s3

# 烧录某个 example（需 cargo-espflash）
cargo install cargo-espflash
cargo espflash flash --release --target xtensa-esp32s3-none-elf \
    --example m1_probe_sensor --monitor
```

## 提 PR 前的检查表

- [ ] `cargo test --workspace --exclude esp32-cam` 通过
- [ ] `cargo clippy -- -D warnings` 无警告
- [ ] `cargo fmt --all` 已运行
- [ ] 添加 / 更新了相关测试（如果改了核心逻辑）
- [ ] CHANGELOG.md 加了简短条目
- [ ] PR 描述里说明 "为什么"（不只是 "做了什么"）

如果改了 trait 定义（`esp32-cam-traits`），还需要：

- [ ] 所有 driver crate 都重新适配并通过 clippy
- [ ] 在 PR 描述里标记 **Breaking change**

## 新增传感器的快速指南

参考 [docs/ADDING_NEW_SENSOR.md](docs/ADDING_NEW_SENSOR.md)。要点：

1. 拷贝 `esp32-cam-ov2640` 为模板
2. 至少跑通 M1 (probe 返回 Ok(true)) 和 M5 (能成图)
3. 在 PR 里附 M5 阶段抓到的 PNG 截图

## 代码风格

- **命名**：寄存器常量与上游 espressif/esp32-camera 保持一致（不加 `REG_` 前缀）
- **错误处理**：driver 用 `Error<I2cE>` 泛型枚举包装；不要 panic
- **no_std**：driver crate 严禁引入 std 依赖
- **注释**：解释 "为什么"，不解释 "做什么"（代码自己说）
- **公开 API**：尽可能暴露 `const` 函数，让用户在编译期就能算出帧缓冲大小等

## 寄存器表来源

新增传感器的初始化序列通常从 [espressif/esp32-camera](https://github.com/espressif/esp32-camera)
（Apache-2.0）拷贝。**请在文件头保留版权声明**：

```rust
//! Initialization sequence adapted from espressif/esp32-camera (Apache-2.0).
//! Original: https://github.com/espressif/esp32-camera/blob/master/sensors/<name>.c
//!
//! Copyright 2010-2024 Espressif Systems (Shanghai) PTE LTD
//! SPDX-License-Identifier: Apache-2.0
```

## 沟通

- **Bug / 功能讨论**：[GitHub Issues](https://github.com/tricorelife-labs/esp32-cam-rs/issues)
- **架构 / 大改**：先开 Issue 讨论，再写 PR

## 许可

提交贡献即同意把代码以 MIT OR Apache-2.0 双许可发布。
