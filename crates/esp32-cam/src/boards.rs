//! 已知开发板的摄像头引脚配置常量。
//!
//! 数据源：[小智 (xiaozhi-esp32)](https://github.com/78/xiaozhi-esp32) 项目
//! `main/boards/<board>/config.h`，以及 ESP32-S3-EYE 官方原理图。
//!
//! # 用法
//!
//! ```ignore
//! use esp32_cam::boards::BREAD_COMPACT_WIFI_S3CAM;
//!
//! let pins = BREAD_COMPACT_WIFI_S3CAM;
//! // pins.d0 = 11, pins.xclk = 15, ...
//! ```
//!
//! # 添加新板
//!
//! 1. 在本文件加 `pub const`，命名遵循 `BOARD_NAME_UPPER_SNAKE`
//! 2. 注释链到原始 datasheet 或 config.h
//! 3. 在 `examples/board_<name>.rs` 加对应 example
//! 4. 更新 [`docs/PIN_MAPPING.md`](../../../../docs/PIN_MAPPING.md)
//!
//! # 不在已知列表里的板子
//!
//! 直接构造 `BoardPins { ... }` 自定义即可。

#![allow(dead_code)]

/// 摄像头 DVP 8-bit 接口 + SCCB + XCLK 全部 GPIO 引脚配置。
///
/// `-1` 表示该信号在该板上未连接（PWDN / RESET 经常如此；
/// SDA/SCL 在某些板上复用主 I²C 总线，所以也可能为 -1）。
#[derive(Debug, Clone, Copy)]
pub struct BoardPins {
    pub name: &'static str,

    // DVP 8-bit data
    pub d0: i8,
    pub d1: i8,
    pub d2: i8,
    pub d3: i8,
    pub d4: i8,
    pub d5: i8,
    pub d6: i8,
    pub d7: i8,

    // 时序信号
    pub xclk: i8,  // 主时钟（MCU → sensor），-1 = 外部晶振
    pub pclk: i8,  // 像素时钟（sensor → MCU）
    pub vsync: i8, // 帧同步
    pub href: i8,  // 行同步 (HSYNC/HREF)

    // SCCB / I²C
    pub sda: i8, // SIOD，-1 = 复用主 I²C
    pub scl: i8, // SIOC，-1 = 复用主 I²C

    // 控制（可选）
    pub pwdn: i8,  // 电源下拉，-1 = NC
    pub reset: i8, // 硬复位，-1 = NC

    /// XCLK 频率（Hz）。OV2640 寄存器表按 24MHz 调，但小智多板用 20MHz 也工作。
    pub xclk_hz: u32,
}

impl BoardPins {
    pub const fn data_pins(&self) -> [i8; 8] {
        [
            self.d0, self.d1, self.d2, self.d3, self.d4, self.d5, self.d6, self.d7,
        ]
    }
}

// =============================================================================
// 小智 (xiaozhi-esp32) 项目支持的全部带摄像头开发板
// =============================================================================

/// 小智 `bread-compact-wifi-s3cam`：DIY 面包板 + ESP32-S3-DevKitC + OV2640 模块。
///
/// **此引脚布局是 ESP32-S3 + OV2640 的事实标准**——
/// 与 ESP32-S3-EYE / kevin-sp-v3-dev / kevin-sp-v4-dev 完全相同。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/bread-compact-wifi-s3cam/config.h>
pub const BREAD_COMPACT_WIFI_S3CAM: BoardPins = BoardPins {
    name: "bread-compact-wifi-s3cam (xiaozhi)",
    d0: 11,
    d1: 9,
    d2: 8,
    d3: 10,
    d4: 12,
    d5: 18,
    d6: 17,
    d7: 16,
    xclk: 15,
    pclk: 13,
    vsync: 6,
    href: 7,
    sda: 4,
    scl: 5,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// ESP32-S3-EYE 官方开发板（与 `BREAD_COMPACT_WIFI_S3CAM` 引脚相同，频率 24MHz）。
///
/// Source: ESP32-S3-EYE 官方原理图。
pub const ESP32_S3_EYE: BoardPins = BoardPins {
    name: "ESP32-S3-EYE",
    d0: 11,
    d1: 9,
    d2: 8,
    d3: 10,
    d4: 12,
    d5: 18,
    d6: 17,
    d7: 16,
    xclk: 15,
    pclk: 13,
    vsync: 6,
    href: 7,
    sda: 4,
    scl: 5,
    pwdn: -1,
    reset: -1,
    xclk_hz: 24_000_000,
};

/// 小智 `kevin-sp-v3-dev`：Kevin SP V3 板（ML307 4G + ESP32-S3 + OV2640）。
///
/// 引脚与 `BREAD_COMPACT_WIFI_S3CAM` 完全一致。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/kevin-sp-v3-dev/config.h>
pub const KEVIN_SP_V3_DEV: BoardPins = BoardPins {
    name: "kevin-sp-v3-dev (xiaozhi)",
    d0: 11,
    d1: 9,
    d2: 8,
    d3: 10,
    d4: 12,
    d5: 18,
    d6: 17,
    d7: 16,
    xclk: 15,
    pclk: 13,
    vsync: 6,
    href: 7,
    sda: 4,
    scl: 5,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// 小智 `kevin-sp-v4-dev`：Kevin SP V4 板（升级版，引脚同 v3）。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/kevin-sp-v4-dev/config.h>
pub const KEVIN_SP_V4_DEV: BoardPins = BoardPins {
    name: "kevin-sp-v4-dev (xiaozhi)",
    d0: 11,
    d1: 9,
    d2: 8,
    d3: 10,
    d4: 12,
    d5: 18,
    d6: 17,
    d7: 16,
    xclk: 15,
    pclk: 13,
    vsync: 6,
    href: 7,
    sda: 4,
    scl: 5,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// 小智 `lichuang-dev`：立创实战派 ESP32-S3 开发板（OV2640，24MHz XCLK）。
///
/// 引脚布局与"标准"差别很大，注意区分。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/lichuang-dev/config.h>
pub const LICHUANG_DEV: BoardPins = BoardPins {
    name: "lichuang-dev (xiaozhi)",
    d0: 16,
    d1: 18,
    d2: 8,
    d3: 17,
    d4: 15,
    d5: 6,
    d6: 4,
    d7: 9,
    xclk: 5,
    pclk: 7,
    vsync: 3,
    href: 46,
    sda: 1,
    scl: 2,
    pwdn: -1,
    reset: -1,
    xclk_hz: 24_000_000,
};

/// 小智 `atoms3r-cam-m12-echo-base`：M5Stack AtomS3R + Cam M12 + Echo Base。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/atoms3r-cam-m12-echo-base/config.h>
pub const ATOMS3R_CAM: BoardPins = BoardPins {
    name: "atoms3r-cam-m12-echo-base (xiaozhi)",
    d0: 3,
    d1: 42,
    d2: 46,
    d3: 48,
    d4: 4,
    d5: 17,
    d6: 11,
    d7: 13,
    xclk: 21,
    pclk: 40,
    vsync: 10,
    href: 14,
    sda: 12,
    scl: 9,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// 小智 `m5stack-core-s3`：M5Stack CoreS3（搭载 OV3660，**不是 OV2640**）。
///
/// **注意**：
/// - XCLK 来自外部 20MHz 晶振，不需要 MCU 输出（`xclk = -1`）
/// - SCCB 走主 I²C 总线（`sda = scl = -1`，由用户外部初始化）
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/m5stack-core-s3/config.h>
pub const M5STACK_CORE_S3: BoardPins = BoardPins {
    name: "m5stack-core-s3 (xiaozhi, OV3660)",
    d0: 39,
    d1: 40,
    d2: 41,
    d3: 42,
    d4: 15,
    d5: 16,
    d6: 48,
    d7: 47,
    xclk: -1,
    pclk: 45,
    vsync: 46,
    href: 38,
    sda: -1,
    scl: -1,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// 小智 `esp32s3-korvo2-v3`：Espressif 官方 Korvo2 v3 音频开发板（带 OV2640 摄像头）。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/esp32s3-korvo2-v3/config.h>
pub const ESP32S3_KORVO2_V3: BoardPins = BoardPins {
    name: "esp32s3-korvo2-v3 (xiaozhi)",
    d0: 13,
    d1: 47,
    d2: 14,
    d3: 3,
    d4: 12,
    d5: 42,
    d6: 41,
    d7: 39,
    xclk: 40,
    pclk: 11,
    vsync: 21,
    href: 38,
    sda: 17,
    scl: 18,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// 小智 `df-s3-ai-cam`：DFRobot S3 AI Cam 成品板。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/df-s3-ai-cam/config.h>
pub const DF_S3_AI_CAM: BoardPins = BoardPins {
    name: "df-s3-ai-cam (xiaozhi)",
    d0: 16,
    d1: 18,
    d2: 21,
    d3: 17,
    d4: 14,
    d5: 7,
    d6: 6,
    d7: 4,
    xclk: 5,
    pclk: 15,
    vsync: 1,
    href: 2,
    sda: 8,
    scl: 9,
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

/// 小智 `waveshare-s3-audio-board`：Waveshare S3 音频板（外接摄像头扩展）。
///
/// **注意**：SCCB 复用主 I²C 总线（`sda = scl = -1`）。
///
/// Source: <https://github.com/78/xiaozhi-esp32/blob/main/main/boards/waveshare-s3-audio-board/config.h>
pub const WAVESHARE_S3_AUDIO_BOARD: BoardPins = BoardPins {
    name: "waveshare-s3-audio-board (xiaozhi)",
    d0: 2,
    d1: 17,
    d2: 18,
    d3: 39,
    d4: 45,
    d5: 46,
    d6: 47,
    d7: 48,
    xclk: 43,
    pclk: 44,
    vsync: 21,
    href: 1,
    sda: -1,
    scl: -1, // 复用主 I²C
    pwdn: -1,
    reset: -1,
    xclk_hz: 20_000_000,
};

// =============================================================================
// 全部已知板列表（顺序：默认推荐 → 等价 → 其他）
// =============================================================================

/// 全部已知带摄像头的开发板（用于自动检测、文档生成等）。
pub const ALL_KNOWN_BOARDS: &[BoardPins] = &[
    BREAD_COMPACT_WIFI_S3CAM,
    ESP32_S3_EYE,
    KEVIN_SP_V3_DEV,
    KEVIN_SP_V4_DEV,
    LICHUANG_DEV,
    ATOMS3R_CAM,
    M5STACK_CORE_S3,
    ESP32S3_KORVO2_V3,
    DF_S3_AI_CAM,
    WAVESHARE_S3_AUDIO_BOARD,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证：4 块板（ESP32-S3-EYE / bread-compact / kevin-v3 / kevin-v4）共享同一引脚布局。
    /// 这套布局是 ESP32-S3 + OV2640 的事实标准。
    #[test]
    fn standard_layout_widely_shared() {
        let standard = BREAD_COMPACT_WIFI_S3CAM;
        for board in [ESP32_S3_EYE, KEVIN_SP_V3_DEV, KEVIN_SP_V4_DEV] {
            assert_eq!(
                board.data_pins(),
                standard.data_pins(),
                "data pins mismatch in {}",
                board.name
            );
            assert_eq!(board.xclk, standard.xclk, "{}: xclk", board.name);
            assert_eq!(board.pclk, standard.pclk, "{}: pclk", board.name);
            assert_eq!(board.vsync, standard.vsync, "{}: vsync", board.name);
            assert_eq!(board.href, standard.href, "{}: href", board.name);
            assert_eq!(board.sda, standard.sda, "{}: sda", board.name);
            assert_eq!(board.scl, standard.scl, "{}: scl", board.name);
        }
    }

    /// 验证：每块板内部不同信号不复用同一 GPIO。
    #[test]
    fn no_gpio_conflicts_within_board() {
        for board in ALL_KNOWN_BOARDS {
            let pins = [
                board.d0,
                board.d1,
                board.d2,
                board.d3,
                board.d4,
                board.d5,
                board.d6,
                board.d7,
                board.xclk,
                board.pclk,
                board.vsync,
                board.href,
                board.sda,
                board.scl,
            ];
            for i in 0..pins.len() {
                for j in (i + 1)..pins.len() {
                    if pins[i] >= 0 && pins[j] >= 0 {
                        assert_ne!(
                            pins[i], pins[j],
                            "{}: GPIO {} 重复使用",
                            board.name, pins[i]
                        );
                    }
                }
            }
        }
    }

    /// 验证：所有 GPIO 不超过 ESP32-S3 的范围 (0-48)。
    #[test]
    fn gpio_in_esp32s3_range() {
        for board in ALL_KNOWN_BOARDS {
            for &p in &[
                board.d0,
                board.d1,
                board.d2,
                board.d3,
                board.d4,
                board.d5,
                board.d6,
                board.d7,
                board.xclk,
                board.pclk,
                board.vsync,
                board.href,
                board.sda,
                board.scl,
            ] {
                assert!(
                    (-1..=48).contains(&p),
                    "{}: GPIO {} 超出 ESP32-S3 范围",
                    board.name,
                    p
                );
            }
        }
    }

    #[test]
    fn known_board_count() {
        // 数量与 docs/XIAOZHI_BOARDS.md 一致
        assert_eq!(ALL_KNOWN_BOARDS.len(), 10);
    }
}
