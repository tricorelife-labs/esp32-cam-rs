# 架构设计

## 1. 分层概览

```
┌────────────────────────────────────────────────────────┐
│  应用层                                                 │
│    let mut cam = Camera::new(ov2640);                  │
│    cam.init()?; cam.capture()?;                        │
└────────────────────────────────────────────────────────┘
                          ▲
┌────────────────────────────────────────────────────────┐
│  esp32-cam (硬件采集层)                                 │
│   - Camera<S> 高级封装                                  │
│   - LCD_CAM 外设 + GDMA + 双缓冲                       │
│   - XCLK 时钟输出                                       │
│   - PSRAM 帧缓冲分配                                    │
└────────────────────────────────────────────────────────┘
                          ▲ depends on
┌────────────────────────────────────────────────────────┐
│  esp32-cam-traits (契约层)                              │
│   - CameraSensor trait                                  │
│   - PixelFormat / Framesize / Resolution / SensorInfo  │
└────────────────────────────────────────────────────────┘
                          ▲ implements
┌────────┬─────────┬─────────┬─────────┬─────────────────┐
│ ov2640 │  ov5640 │ ov7670  │ gc0308  │ ... (新增)      │
└────────┴─────────┴─────────┴─────────┴─────────────────┘
```

## 2. 设计原则

### 2.1 trait 抽象的边界

**`CameraSensor` trait 包含的内容**：
- 寄存器初始化序列（每个传感器不同）
- 分辨率切换
- 像素格式切换
- 探测函数（probe）
- 翻转/亮度等 ISP 参数

**不包含的内容**（在主 crate `esp32-cam`）：
- LCD_CAM 外设配置（DVP 时序对所有传感器一致）
- DMA 描述符（与传感器无关）
- 帧缓冲管理
- XCLK 时钟生成

**理由**：DVP 接口本身是行业标准，时序不依赖具体传感器。把它放在主 crate
意味着：加新传感器时，**完全不用碰 LCD_CAM/DMA 代码**。

### 2.2 所有权模型

driver 持有 I2C：

```rust
pub struct Ov2640<I2C> { i2c: I2C, ... }
```

而非：

```rust
// 不采用：方法每次接收 I2C 引用
fn init(&mut self, i2c: &mut I) { ... }
```

**理由**：
- 关联 `Error` 类型可干净包含 `I2C::Error`，不需要 GAT
- 多设备共享 I2C 时，使用 [`embedded-hal-bus`](https://docs.rs/embedded-hal-bus)
  的 `RefCellDevice` 解决（标准做法）

### 2.3 `probe` 是个例外

```rust
// trait 上有方法版（用于已构造 driver）
fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error>;

// crate 根上还有自由函数版（用于自动检测，无需构造 driver）
pub fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error>;
```

`esp32-cam-detect` 使用自由函数版，因为它在还没构造任何 driver 时
就需要询问总线。

## 3. 数据流（运行时）

### 3.1 启动序列

```
boot
  ├── esp_hal::init()
  ├── 启动 PSRAM
  ├── 启动 XCLK (LEDC 24MHz)            ──→ 摄像头开始内部时序
  ├── 配置 I²C/SCCB
  ├── sensor.init()                     ──→ 写 ~200 个寄存器
  │     └── 切到 Sensor bank → 写 → 切到 DSP bank → 写
  ├── sensor.set_framesize(QVGA)        ──→ 写 zoom 寄存器
  ├── sensor.set_format(JPEG)           ──→ 写 IMAGE_MODE
  ├── 配置 LCD_CAM (PCLK/VSYNC/HREF + D0..D7)
  ├── 启动 GDMA 链 (PSRAM 帧缓冲 ping-pong)
  └── 进入 capture loop
```

### 3.2 抓帧时序

```
事件                                  状态
───────────────────────────────────  ──────────────
摄像头 VSYNC 下降 (帧开始)           DMA 启动
  HREF 1 (行 1 像素)                 D0..D7 → DMA buf[0..640]
  HREF 2                             buf[640..1280]
  ...
  HREF 240                           buf[..150KB]
摄像头 VSYNC 上升 (帧结束)           DMA 中断 → 切换 ping-pong
应用读 buf, 推流                     另一缓冲在采集下一帧
```

### 3.3 命令路径（带 WiFi 的完整应用）

```
浏览器 ──HTTP POST /camera/start──▶ ESP32
                                     ├── cam.init()
                                     └── cam.set_framesize(QVGA)
                                          
浏览器 ──WS /stream──◀── ESP32 ◀── DMA 中断
                          │
                          └── for each frame:
                                ws.send(VCAM_HEADER + jpeg_data)
```

## 4. 关键技术决策

### 4.1 为什么选 ESP32-S3？

| 芯片 | 摄像头采集外设 | 状态 |
|------|--------------|------|
| ESP32 (经典) | I2S 并行模式 | esp-hal 暂未实现 |
| ESP32-S2 | I2S camera | esp-hal 暂未实现 |
| **ESP32-S3** | **LCD_CAM 专用外设** | **esp-hal 已支持 ✅** |
| ESP32-P4 | MIPI-CSI / DVP + 硬件 JPEG | esp-hal 早期阶段 |

S3 是当前**唯一**有成熟 Rust HAL 支持的选项。

### 4.2 为什么不依赖 esp-idf C 库？

- 减少依赖：纯 Rust 不需要 ESP-IDF 安装
- 链接简单：`no_std` 直接 link，不需要 cmake
- 透明度：每条 SCCB 写入都看得到，方便调试
- 学习价值：摄像头硬件接口本身比想象简单

代价：
- ❌ 没有现成的 JPEG 软件编码（用 `jpeg-encoder` crate 解决）
- ❌ 寄存器表只能从 C 库人肉抄过来（一次性工作）
- ❌ 早期 bug 多（这是社区第一次做这件事）

### 4.3 PSRAM 是硬要求

帧缓冲大小：

| 分辨率 | RGB565 | YUV422 | JPEG (典型) |
|--------|--------|--------|------------|
| QVGA   | 150 KB | 150 KB | 5–20 KB    |
| VGA    | 600 KB | 600 KB | 20–50 KB   |
| UXGA   | 3.7 MB | 3.7 MB | 100–300 KB |

ESP32-S3 SRAM 仅 ~512KB（还要分给堆栈、WiFi 缓冲等），帧缓冲必须放 PSRAM。

GDMA 描述符要求：**描述符本身放 SRAM，数据缓冲可在 PSRAM**。
我们用链式描述符 + ping-pong 实现连续采集。

## 5. 开源协作模型

### 5.1 加新传感器流程

完全独立的 PR：

```
新建 crates/esp32-cam-XXXX/
  ├── Cargo.toml          (template 拷贝)
  ├── src/lib.rs          (实现 CameraSensor trait)
  ├── src/regs.rs
  └── src/init_table.rs

修改：
  + esp32-cam-detect/Cargo.toml   (添加 optional dep + feature)
  + esp32-cam-detect/src/lib.rs   (添加 #[cfg(feature)] 分支)
  + Cargo.toml workspace.members
```

主 crate / traits crate **零修改**，这是 trait 抽象的核心红利。

### 5.2 版本兼容

- traits crate semver 严格遵守 — 任何 trait 修改都是 breaking
- driver crate 可独立升版 (OV2640 升 0.2 不影响 OV5640 0.1)
- 主 crate 只对 traits crate 主版本敏感

详见 [ADDING_NEW_SENSOR.md](ADDING_NEW_SENSOR.md)。
