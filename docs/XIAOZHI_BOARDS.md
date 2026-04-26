# 小智项目 (xiaozhi-esp32) 兼容性矩阵

esp32-cam-rs 把 [小智 (xiaozhi-esp32)](https://github.com/78/xiaozhi-esp32)
项目所有带摄像头的开发板作为**首要验证目标** —— 这些板子已经把 OV2640
（或同类 DVP 摄像头）焊好，只需烧 esp32-cam-rs 的 firmware 就能复用作硬件验证。

## 9 块小智带摄像头开发板（v1.x 最新版）

| 板子 | 用途 | 摄像头 | XCLK | 引脚布局 |
|------|------|--------|------|---------|
| [`bread-compact-wifi-s3cam`](#bread-compact-wifi-s3cam) | DIY 面包板 | OV2640 | 20MHz | **标准** |
| [`kevin-sp-v3-dev`](#kevin-sp-v3v4-dev) | Kevin SP V3 + ML307 4G | OV2640 | 20MHz | **标准** |
| [`kevin-sp-v4-dev`](#kevin-sp-v3v4-dev) | Kevin SP V4 + ML307 4G | OV2640 | 20MHz | **标准** |
| [`lichuang-dev`](#lichuang-dev) | 立创实战派 | OV2640 | **24MHz** | 自定义 |
| [`atoms3r-cam-m12-echo-base`](#atoms3r-cam-m12-echo-base) | M5Stack AtomS3R + Echo Base | M12 镜头 | 20MHz | 自定义 |
| [`m5stack-core-s3`](#m5stack-core-s3) | M5Stack CoreS3 | **OV3660** | 外部晶振 | 自定义 |
| [`esp32s3-korvo2-v3`](#esp32s3-korvo2-v3) | Espressif Korvo2 v3 | OV2640 | 20MHz | 自定义 |
| [`df-s3-ai-cam`](#df-s3-ai-cam) | DFRobot 成品 | OV2640 | 20MHz | 自定义 |
| [`waveshare-s3-audio-board`](#waveshare-s3-audio-board) | Waveshare 音频板 | 外接 | 20MHz | 自定义 |

加 `ESP32_S3_EYE`（Espressif 官方）共 10 个常量。

## 推荐验证路径（按性价比 + 易用度排序）

| 优先级 | 硬件 | 来源 | 价格 | 备注 |
|-------|------|------|------|------|
| 🥇 | **DF-S3-AI-CAM** | DFRobot | ¥200 | 即买即用，国内电商有货 |
| 🥈 | **立创 lichuang-dev** | 立创商城 | ¥150 | 注意引脚布局非标准 |
| 🥉 | **DIY bread-compact-wifi-s3cam** | 自制 | ¥140 | DevKitC + OV2640 模块自接 |
| ⭐ | **ESP32-S3-EYE** | 乐鑫官方 | 自查 | 全球可购，文档最齐 |

## 在代码中使用

```rust
use esp32_cam::boards::{BREAD_COMPACT_WIFI_S3CAM, ESP32_S3_EYE, LICHUANG_DEV};

// 直接用预定义常量
let pins = ESP32_S3_EYE;
println!("D0 = GPIO {}", pins.d0);    // 11
println!("XCLK = GPIO {}", pins.xclk); // 15
println!("XCLK frequency = {} Hz", pins.xclk_hz); // 24_000_000

// 不在已知列表的板子，自定义
let custom = BoardPins {
    name: "my-custom-board",
    d0: 5, d1: 18, d2: 19, ...
    ..ESP32_S3_EYE  // 用 EYE 的默认值填充未指定的字段
};
```

每块板还配套一个 `examples/board_<name>.rs`，烧入即用：

```bash
cargo espflash flash --release --target xtensa-esp32s3-none-elf \
    --example board_bread_s3cam --monitor
```

---

## 引脚配置详情

### bread-compact-wifi-s3cam

DIY 面包板，最容易自制。引脚对应 `BREAD_COMPACT_WIFI_S3CAM` 常量。

```
D0=GPIO11  D1=GPIO9   D2=GPIO8   D3=GPIO10
D4=GPIO12  D5=GPIO18  D6=GPIO17  D7=GPIO16
XCLK=GPIO15 (20MHz)   PCLK=GPIO13
VSYNC=GPIO6           HREF=GPIO7
SDA=GPIO4 (SIOD)      SCL=GPIO5 (SIOC)
PWDN=NC               RESET=NC
```

[原始 config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/bread-compact-wifi-s3cam/config.h)

### kevin-sp-v3/v4-dev

Kevin SP V3/V4，集成 ML307 4G 模组 + ESP32-S3 + OV2640。
**引脚布局与 bread-compact-wifi-s3cam 完全一致。**

[v3 config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/kevin-sp-v3-dev/config.h) ·
[v4 config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/kevin-sp-v4-dev/config.h)

### lichuang-dev

立创商城实战派开发板。引脚和 SDA 都不一样，注意区分。

```
D0=GPIO16  D1=GPIO18  D2=GPIO8   D3=GPIO17
D4=GPIO15  D5=GPIO6   D6=GPIO4   D7=GPIO9
XCLK=GPIO5 (24MHz!)   PCLK=GPIO7
VSYNC=GPIO3           HREF=GPIO46
SDA=GPIO1             SCL=GPIO2
```

[config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/lichuang-dev/config.h)

### atoms3r-cam-m12-echo-base

M5Stack AtomS3R + Cam M12 + Echo Base 三件套。引脚布局又是另一种。

```
D0=GPIO3   D1=GPIO42  D2=GPIO46  D3=GPIO48
D4=GPIO4   D5=GPIO17  D6=GPIO11  D7=GPIO13
XCLK=GPIO21 (20MHz)   PCLK=GPIO40
VSYNC=GPIO10          HREF=GPIO14
SDA=GPIO12            SCL=GPIO9
```

[config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/atoms3r-cam-m12-echo-base/config.h)

### m5stack-core-s3

⚠️ **特殊**：用 OV3660（不是 OV2640），XCLK 来自外部晶振，SCCB 复用主 I²C 总线。

```
D0=GPIO39  D1=GPIO40  D2=GPIO41  D3=GPIO42
D4=GPIO15  D5=GPIO16  D6=GPIO48  D7=GPIO47
XCLK=NC (外部 20MHz)  PCLK=GPIO45
VSYNC=GPIO46          HREF=GPIO38
SDA=NC, SCL=NC (主 I²C)
```

`esp32-cam-rs` 当前对 OV3660 的支持是 stub（仅 probe），完整 driver 待 P3+ 阶段。

[config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/m5stack-core-s3/config.h)

### esp32s3-korvo2-v3

Espressif 官方 Korvo2 v3 音频开发板（带 OV2640 摄像头扩展）。

```
D0=GPIO13  D1=GPIO47  D2=GPIO14  D3=GPIO3
D4=GPIO12  D5=GPIO42  D6=GPIO41  D7=GPIO39
XCLK=GPIO40 (20MHz)   PCLK=GPIO11
VSYNC=GPIO21          HREF=GPIO38
SDA=GPIO17            SCL=GPIO18
```

[config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/esp32s3-korvo2-v3/config.h)

### df-s3-ai-cam

DFRobot S3 AI Cam 一体化成品板。

```
D0=GPIO16  D1=GPIO18  D2=GPIO21  D3=GPIO17
D4=GPIO14  D5=GPIO7   D6=GPIO6   D7=GPIO4
XCLK=GPIO5 (20MHz)    PCLK=GPIO15
VSYNC=GPIO1           HREF=GPIO2
SDA=GPIO8             SCL=GPIO9
```

[config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/df-s3-ai-cam/config.h)

### waveshare-s3-audio-board

Waveshare ESP32-S3 音频板 + 外接摄像头。SCCB 复用主 I²C 总线。

```
D0=GPIO2   D1=GPIO17  D2=GPIO18  D3=GPIO39
D4=GPIO45  D5=GPIO46  D6=GPIO47  D7=GPIO48
XCLK=GPIO43 (20MHz)   PCLK=GPIO44
VSYNC=GPIO21          HREF=GPIO1
SDA=NC, SCL=NC (主 I²C @ GPIO 11/10)
```

[config.h](https://github.com/78/xiaozhi-esp32/blob/main/main/boards/waveshare-s3-audio-board/config.h)

---

## 重要发现：事实标准引脚布局

**4 块板共享同一布局**：
- ESP32-S3-EYE
- bread-compact-wifi-s3cam
- kevin-sp-v3-dev
- kevin-sp-v4-dev

```
D0..D7 = GPIO 11/9/8/10/12/18/17/16
XCLK = GPIO 15
PCLK = GPIO 13
VSYNC = GPIO 6
HREF = GPIO 7
SDA = GPIO 4, SCL = GPIO 5
```

如果你自己设计 ESP32-S3 + OV2640 板子，**用这套布局** —— 兼容生态最广。
boards.rs 的单元测试 `standard_layout_widely_shared` 会持续验证这个不变量。

## XCLK 频率：20MHz vs 24MHz

| 频率 | 用此频率的板子 | 备注 |
|------|---------------|------|
| 20MHz | bread-compact / kevin / atoms3r / m5stack / korvo2 / df / waveshare | 小智多数 |
| **24MHz** | ESP32-S3-EYE / **lichuang-dev** | OV2640 寄存器表理想频率 |

**`esp32-cam-ov2640` 的 init 寄存器表是按 24MHz 调的**。20MHz 也能跑，
但帧率会略低（数据手册明示 OV2640 时钟范围 6-48MHz）。我们的 `BoardPins.xclk_hz`
字段记录每块板原生频率，用户选择遵循小智还是统一 24MHz 自定。
