# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Added — 项目初始化

- **Workspace 结构**：7 个 crate (1 主 + 1 trait + 4 sensor drivers + 1 detect)
- **`esp32-cam-traits`**：`CameraSensor` trait 契约层定义
  - `PixelFormat`（RGB565/YUV422/JPEG/Grayscale/Raw8/Raw10）
  - `Framesize`（QQVGA → QSXGA 完整枚举）
  - `Resolution` / `SensorInfo` / `SensorKind`
- **`esp32-cam-ov2640`**：OV2640 driver 完整骨架
  - SCCB 协议层
  - 全部寄存器常量定义
  - `set_format` 已实现（RGB565/YUV422/JPEG/Grayscale/Raw8）
  - `init` / `set_framesize` 占位（待 M3 阶段从 espressif/esp32-camera 移植寄存器表）
- **`esp32-cam-ov5640` / `esp32-cam-ov7670` / `esp32-cam-gc0308`**：占位 stub，
  仅 `probe` 函数可用，其他方法返回 `NotImplemented`
- **`esp32-cam-detect`**：跨传感器自动检测，feature flags 控制要纳入哪些
- **`esp32-cam`**：主 crate 骨架，`Camera<S>` 高级封装，LCD_CAM/DMA/PSRAM 模块占位
- **文档**：
  - `docs/ARCHITECTURE.md` — 分层设计、所有权模型、关键决策
  - `docs/ADDING_NEW_SENSOR.md` — 新传感器贡献指南
  - `docs/PIN_MAPPING.md` — ESP32-S3-EYE / DevKitC GPIO 映射
- **Examples**：M0-M6 + auto_detect 占位文件，含详细验证标准注释
- **工具**：`tools/dump_to_png.py` (M5 阶段 PC 端帧还原脚本)

### 验证

- ✅ traits crate 在 host stable Rust 下 `cargo check` 通过
- ✅ 4 个 driver crate 在 host 下 `cargo check` 通过
- ✅ detect crate 在 host 下 `cargo check` 通过
- ✅ esp32-cam (主 crate, --no-default-features) 在 host 下 `cargo check` 通过
- ✅ 9 个单元测试全部通过（traits 格式/分辨率 6 个 + vcam 协议 3 个）
- ⏳ esp-hal 集成 + 实际 ESP32-S3 烧录验证：等硬件到货后

### Added — 第 2 轮迭代

- **OV2640 寄存器表完整移植**（从 `espressif/esp32-camera v2.1.2`）：
  - SETTINGS_CIF 上电主序列（170 行寄存器写入）
  - SETTINGS_TO_CIF / SVGA / UXGA 三个传感器模式切换序列
  - SETTINGS_JPEG / RGB565 / YUV422 三个格式切换序列
  - RATIO_TABLE 9 种 aspect ratio
  - BRIGHTNESS / CONTRAST / SATURATION / AGC_GAIN 调节表
- **OV2640 driver 完整方法实现**：
  - `init` / `set_framesize` / `set_format` 全部可用
  - `set_flip` / `set_brightness` / `set_contrast` / `set_saturation`
  - `set_aspect_ratio` 支持 9 种宽高比
- **VCAM 协议**：从 voice-agent-mcp 移植轻量级视频流协议到主 crate
  - 握手序列化 + 帧头序列化
  - 含 3 个单元测试
- **CI workflow** (.github/workflows/ci.yml)：
  - host 端 fmt + clippy + check + test 全部检查
  - ESP32-S3 真实编译（espup 工具链）
  - publish dry-run 验证可发布性
- **PR 模板** + 新增传感器贡献检查清单

## 路线图

- **P1**（当前）：搭建框架 + OV2640 跑通 M0-M6
- **P2**：OV5640 完整实现
- **P3**：OV7670 完整实现
- **P4**：GC0308 完整实现（验证跨厂商抽象）
- **P5**：GC2145 / NT99141 / 更多
- **P6**：发布到 crates.io
