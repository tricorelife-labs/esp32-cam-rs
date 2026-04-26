//! OV2640 寄存器初始化序列。
//!
//! 数据移植自 [espressif/esp32-camera v2.1.2](https://github.com/espressif/esp32-camera)
//! 的 `sensors/private_include/ov2640_settings.h`。
//!
//! 原始来源：OpenMV 项目（MIT 许可），由 Espressif 移植到 ESP32 (Apache-2.0)。
//!
//! ```text
//! Copyright 2015-2016 Espressif Systems (Shanghai) PTE LTD
//! Copyright 2013-2014 Ibrahim Abdelkader (OpenMV)
//! SPDX-License-Identifier: Apache-2.0 OR MIT
//! ```

#![allow(clippy::unreadable_literal)]

use esp32_cam_traits::{Framesize, PixelFormat};

use crate::regs::*;

// =============================================================================
// 上电主序列：30fps @ 24MHz XCLK
// =============================================================================

/// 上电主初始化序列：写完后进入 CIF 分辨率，DSP / JPEG / DVP 全部就绪。
///
/// 后续根据需要切换分辨率（`SETTINGS_TO_*`）和格式（`SETTINGS_*` JPEG/RGB565/YUV422）。
pub const SETTINGS_CIF: &[(u8, u8)] = &[
    (BANK_SEL, BANK_DSP),
    (0x2C, 0xFF),
    (0x2E, 0xDF),
    (BANK_SEL, BANK_SENSOR),
    (0x3C, 0x32),
    (CLKRC, 0x01),
    (COM2, COM2_OUT_DRIVE_3X),
    (REG04, REG04_DEFAULT),
    (
        COM8,
        COM8_DEFAULT | COM8_BNDF_EN | COM8_AGC_EN | COM8_AEC_EN,
    ),
    (COM9, COM9_DEFAULT | (COM9_AGC_GAIN_8X << 5)),
    (0x2C, 0x0C),
    (0x33, 0x78),
    (0x3A, 0x33),
    (0x3B, 0xFB),
    (0x3E, 0x00),
    (0x43, 0x11),
    (0x16, 0x10),
    (0x39, 0x92),
    (0x35, 0xDA),
    (0x22, 0x1A),
    (0x37, 0xC3),
    (0x23, 0x00),
    (ARCOM2, 0xC0),
    (0x06, 0x88),
    (0x07, 0xC0),
    (COM4, 0x87),
    (0x0E, 0x41),
    (0x4C, 0x00),
    (0x4A, 0x81),
    (0x21, 0x99),
    (AEW, 0x40),
    (AEB, 0x38),
    (VV, (8 << 4) | (2 & 0x0F)), // VV_AGC_TH_SET(8, 2)
    (0x5C, 0x00),
    (0x63, 0x00),
    (HISTO_LOW, 0x70),
    (HISTO_HIGH, 0x80),
    (0x7C, 0x05),
    (0x20, 0x80),
    (0x28, 0x30),
    (0x6C, 0x00),
    (0x6D, 0x80),
    (0x6E, 0x00),
    (0x70, 0x02),
    (0x71, 0x94),
    (0x73, 0xC1),
    (0x3D, 0x34),
    (0x5A, 0x57),
    (BD50, 0xBB),
    (BD60, 0x9C),
    (COM7, COM7_RES_CIF),
    (HSTART, 0x11),
    (HSTOP, 0x43),
    (VSTART, 0x00),
    (VSTOP, 0x25),
    (REG32, 0x89),
    (0x37, 0xC0),
    (BD50, 0xCA),
    (BD60, 0xA8),
    (0x6D, 0x00),
    (0x3D, 0x38),
    (BANK_SEL, BANK_DSP),
    (0xE5, 0x7F),
    (MC_BIST, MC_BIST_RESET | MC_BIST_BOOT_ROM_SEL),
    (0x41, 0x24),
    (RESET, RESET_JPEG | RESET_DVP),
    (0x76, 0xFF),
    (0x33, 0xA0),
    (0x42, 0x20),
    (0x43, 0x18),
    (0x4C, 0x00),
    (CTRL3, CTRL3_WPC_EN | 0x10),
    (0x88, 0x3F),
    (0xD7, 0x03),
    (0xD9, 0x10),
    (R_DVP_SP, R_DVP_SP_AUTO_MODE | 0x02),
    (0xC8, 0x08),
    (0xC9, 0x80),
    (BPADDR, 0x00),
    (BPDATA, 0x00),
    (BPADDR, 0x03),
    (BPDATA, 0x48),
    (BPDATA, 0x48),
    (BPADDR, 0x08),
    (BPDATA, 0x20),
    (BPDATA, 0x10),
    (BPDATA, 0x0E),
    (0x90, 0x00),
    (0x91, 0x0E),
    (0x91, 0x1A),
    (0x91, 0x31),
    (0x91, 0x5A),
    (0x91, 0x69),
    (0x91, 0x75),
    (0x91, 0x7E),
    (0x91, 0x88),
    (0x91, 0x8F),
    (0x91, 0x96),
    (0x91, 0xA3),
    (0x91, 0xAF),
    (0x91, 0xC4),
    (0x91, 0xD7),
    (0x91, 0xE8),
    (0x91, 0x20),
    (0x92, 0x00),
    (0x93, 0x06),
    (0x93, 0xE3),
    (0x93, 0x05),
    (0x93, 0x05),
    (0x93, 0x00),
    (0x93, 0x04),
    (0x93, 0x00),
    (0x93, 0x00),
    (0x93, 0x00),
    (0x93, 0x00),
    (0x93, 0x00),
    (0x93, 0x00),
    (0x93, 0x00),
    (0x96, 0x00),
    (0x97, 0x08),
    (0x97, 0x19),
    (0x97, 0x02),
    (0x97, 0x0C),
    (0x97, 0x24),
    (0x97, 0x30),
    (0x97, 0x28),
    (0x97, 0x26),
    (0x97, 0x02),
    (0x97, 0x98),
    (0x97, 0x80),
    (0x97, 0x00),
    (0x97, 0x00),
    (0xA4, 0x00),
    (0xA8, 0x00),
    (0xC5, 0x11),
    (0xC6, 0x51),
    (0xBF, 0x80),
    (0xC7, 0x10),
    (0xB6, 0x66),
    (0xB8, 0xA5),
    (0xB7, 0x64),
    (0xB9, 0x7C),
    (0xB3, 0xAF),
    (0xB4, 0x97),
    (0xB5, 0xFF),
    (0xB0, 0xC5),
    (0xB1, 0x94),
    (0xB2, 0x0F),
    (0xC4, 0x5C),
    (CTRL1, 0xFD),
    (0x7F, 0x00),
    (0xE5, 0x1F),
    (0xE1, 0x67),
    (0xDD, 0x7F),
    (IMAGE_MODE, 0x00),
    (RESET, 0x00),
    (R_BYPASS, R_BYPASS_DSP_EN),
];

// =============================================================================
// 切换到 CIF / SVGA / UXGA 模式 (传感器输出窗口 + DSP 内部尺寸)
// =============================================================================

/// 切到 CIF 模式（传感器内部 400×296）。
pub const SETTINGS_TO_CIF: &[(u8, u8)] = &[
    (BANK_SEL, BANK_SENSOR),
    (COM7, COM7_RES_CIF),
    // 传感器输出窗口
    (COM1, 0x0A),
    (REG32, REG32_CIF),
    (HSTART, 0x11),
    (HSTOP, 0x43),
    (VSTART, 0x00),
    (VSTOP, 0x25),
    (BD50, 0xCA),
    (BD60, 0xA8),
    (0x5A, 0x23),
    (0x6D, 0x00),
    (0x3D, 0x38),
    (0x39, 0x92),
    (0x35, 0xDA),
    (0x22, 0x1A),
    (0x37, 0xC3),
    (0x23, 0x00),
    (ARCOM2, 0xC0),
    (0x06, 0x88),
    (0x07, 0xC0),
    (COM4, 0x87),
    (0x0E, 0x41),
    (0x4C, 0x00),
    (BANK_SEL, BANK_DSP),
    (RESET, RESET_DVP),
    (HSIZE8, 0x32),
    (VSIZE8, 0x25),
    (SIZEL, 0x00),
    (HSIZE, 0x64),
    (VSIZE, 0x4A),
    (XOFFL, 0x00),
    (YOFFL, 0x00),
    (VHYX, 0x00),
    (TEST, 0x00),
    (CTRL2, CTRL2_DCW_EN | 0x1D),
    (CTRLI, CTRLI_LP_DP | 0x00),
];

/// 切到 SVGA 模式（传感器内部 800×600）。
pub const SETTINGS_TO_SVGA: &[(u8, u8)] = &[
    (BANK_SEL, BANK_SENSOR),
    (COM7, COM7_RES_SVGA),
    (COM1, 0x0A),
    (REG32, REG32_SVGA),
    (HSTART, 0x11),
    (HSTOP, 0x43),
    (VSTART, 0x00),
    (VSTOP, 0x4B),
    (0x37, 0xC0),
    (BD50, 0xCA),
    (BD60, 0xA8),
    (0x5A, 0x23),
    (0x6D, 0x00),
    (0x3D, 0x38),
    (0x39, 0x92),
    (0x35, 0xDA),
    (0x22, 0x1A),
    (0x37, 0xC3),
    (0x23, 0x00),
    (ARCOM2, 0xC0),
    (0x06, 0x88),
    (0x07, 0xC0),
    (COM4, 0x87),
    (0x0E, 0x41),
    (0x42, 0x03),
    (0x4C, 0x00),
    (BANK_SEL, BANK_DSP),
    (RESET, RESET_DVP),
    (HSIZE8, 0x64),
    (VSIZE8, 0x4B),
    (SIZEL, 0x00),
    (HSIZE, 0xC8),
    (VSIZE, 0x96),
    (XOFFL, 0x00),
    (YOFFL, 0x00),
    (VHYX, 0x00),
    (TEST, 0x00),
    (CTRL2, CTRL2_DCW_EN | 0x1D),
    (CTRLI, CTRLI_LP_DP | 0x00),
];

/// 切到 UXGA 模式（传感器内部 1600×1200）。
pub const SETTINGS_TO_UXGA: &[(u8, u8)] = &[
    (BANK_SEL, BANK_SENSOR),
    (COM7, COM7_RES_UXGA),
    (COM1, 0x0F),
    (REG32, REG32_UXGA),
    (HSTART, 0x11),
    (HSTOP, 0x75),
    (VSTART, 0x01),
    (VSTOP, 0x97),
    (0x3D, 0x34),
    (BD50, 0xBB),
    (BD60, 0x9C),
    (0x5A, 0x57),
    (0x6D, 0x80),
    (0x39, 0x82),
    (0x23, 0x00),
    (0x07, 0xC0),
    (0x4C, 0x00),
    (0x35, 0x88),
    (0x22, 0x0A),
    (0x37, 0x40),
    (ARCOM2, 0xA0),
    (0x06, 0x02),
    (COM4, 0xB7),
    (0x0E, 0x01),
    (0x42, 0x83),
    (BANK_SEL, BANK_DSP),
    (RESET, RESET_DVP),
    (HSIZE8, 0xC8),
    (VSIZE8, 0x96),
    (SIZEL, 0x00),
    (HSIZE, 0x90),
    (VSIZE, 0x2C),
    (XOFFL, 0x00),
    (YOFFL, 0x00),
    (VHYX, 0x88),
    (TEST, 0x00),
    (CTRL2, CTRL2_DCW_EN | 0x1D),
    (CTRLI, 0x00),
];

// =============================================================================
// 输出格式切换
// =============================================================================

/// JPEG 模式（OV2640 硬件 JPEG 编码器）。
pub const SETTINGS_JPEG: &[(u8, u8)] = &[
    (BANK_SEL, BANK_DSP),
    (RESET, RESET_JPEG | RESET_DVP),
    (IMAGE_MODE, IMAGE_MODE_JPEG_EN | IMAGE_MODE_HREF_VSYNC),
    (0xD7, 0x03),
    (0xE1, 0x77),
    (0xE5, 0x1F),
    (0xD9, 0x10),
    (0xDF, 0x80),
    (0x33, 0x80),
    (0x3C, 0x10),
    (0xEB, 0x30),
    (0xDD, 0x7F),
    (RESET, 0x00),
];

/// YUV422 输出。
pub const SETTINGS_YUV422: &[(u8, u8)] = &[
    (BANK_SEL, BANK_DSP),
    (RESET, RESET_DVP),
    (IMAGE_MODE, IMAGE_MODE_YUV422),
    (0xD7, 0x01),
    (0xE1, 0x67),
    (RESET, 0x00),
];

/// RGB565 输出。
pub const SETTINGS_RGB565: &[(u8, u8)] = &[
    (BANK_SEL, BANK_DSP),
    (RESET, RESET_DVP),
    (IMAGE_MODE, IMAGE_MODE_RGB565),
    (0xD7, 0x03),
    (0xE1, 0x77),
    (RESET, 0x00),
];

// =============================================================================
// 公开 API：被 driver 调用
// =============================================================================

/// 上电完整初始化序列（在 `init` 中调用）。
pub const DEFAULT_REGS: &[(u8, u8)] = SETTINGS_CIF;

/// Aspect ratio 偏移表（来自上游 `ratio_table[]`）。
/// 每项: (offset_x, offset_y, max_x, max_y)
pub const RATIO_TABLE: &[(u16, u16, u16, u16)] = &[
    (0, 0, 1600, 1200),   // 4:3
    (8, 72, 1584, 1056),  // 3:2
    (0, 100, 1600, 1000), // 16:10
    (0, 120, 1600, 960),  // 5:3
    (0, 150, 1600, 900),  // 16:9
    (2, 258, 1596, 684),  // 21:9
    (50, 0, 1500, 1200),  // 5:4
    (200, 0, 1200, 1200), // 1:1
    (462, 0, 676, 1200),  // 9:16
];

/// OV2640 内部"传感器模式"分类。
///
/// 不同最终分辨率需要先把传感器切到对应内部模式（CIF/SVGA/UXGA），
/// 再用 DSP 的缩放窗口（HSIZE/VSIZE/ZOOM）输出最终尺寸。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorMode {
    Cif,  //  ≤ CIF (400×296)
    Svga, //  ≤ SVGA (800×600)
    Uxga, //  ≤ UXGA (1600×1200)
}

impl SensorMode {
    pub const fn for_framesize(fs: Framesize) -> Self {
        match fs {
            Framesize::QQVGA
            | Framesize::QCIF
            | Framesize::HQVGA
            | Framesize::QVGA
            | Framesize::CIF => Self::Cif,
            Framesize::HVGA | Framesize::VGA | Framesize::SVGA => Self::Svga,
            _ => Self::Uxga,
        }
    }

    pub const fn settings(self) -> &'static [(u8, u8)] {
        match self {
            Self::Cif => SETTINGS_TO_CIF,
            Self::Svga => SETTINGS_TO_SVGA,
            Self::Uxga => SETTINGS_TO_UXGA,
        }
    }
}

/// 给定目标 framesize，返回需要写的"切换到 CIF/SVGA/UXGA 模式"寄存器组。
///
/// 注意：完整的分辨率切换还需要 driver 在写完这一组后配置 DSP 缩放窗口
/// (HSIZE/VSIZE/ZOOM)，见 driver 的 `write_window` 实现。本函数仅暴露
/// 给希望手动分步控制的高级用户。
#[allow(dead_code)]
pub fn framesize_regs(fs: Framesize) -> &'static [(u8, u8)] {
    SensorMode::for_framesize(fs).settings()
}

/// 给定像素格式，返回对应寄存器组。
pub fn format_regs(fmt: PixelFormat) -> &'static [(u8, u8)] {
    match fmt {
        PixelFormat::Rgb565 => SETTINGS_RGB565,
        PixelFormat::Yuv422 => SETTINGS_YUV422,
        PixelFormat::Grayscale => SETTINGS_YUV422, // 通过 YUV422 取 Y 通道
        PixelFormat::Jpeg => SETTINGS_JPEG,
        PixelFormat::Raw8 | PixelFormat::Raw10 => &[],
        _ => &[],
    }
}

// =============================================================================
// ISP 调节寄存器表（亮度 / 对比度 / 饱和度 / 特效 / 白平衡）
// =============================================================================

/// 亮度 -2..+2，索引为 (level + 2)。
pub const BRIGHTNESS_REGS: [[u8; 5]; 5] = [
    [0x00, 0x04, 0x09, 0x00, 0x00], // -2
    [0x00, 0x04, 0x09, 0x10, 0x00], // -1
    [0x00, 0x04, 0x09, 0x20, 0x00], //  0
    [0x00, 0x04, 0x09, 0x30, 0x00], // +1
    [0x00, 0x04, 0x09, 0x40, 0x00], // +2
];

pub const BRIGHTNESS_HEADER: [u8; 5] = [BPADDR, BPDATA, BPADDR, BPDATA, BPDATA];

/// 对比度 -2..+2。
pub const CONTRAST_REGS: [[u8; 7]; 5] = [
    [0x00, 0x04, 0x07, 0x20, 0x18, 0x34, 0x06],
    [0x00, 0x04, 0x07, 0x20, 0x1C, 0x2A, 0x06],
    [0x00, 0x04, 0x07, 0x20, 0x20, 0x20, 0x06],
    [0x00, 0x04, 0x07, 0x20, 0x24, 0x16, 0x06],
    [0x00, 0x04, 0x07, 0x20, 0x28, 0x0C, 0x06],
];

pub const CONTRAST_HEADER: [u8; 7] = [BPADDR, BPDATA, BPADDR, BPDATA, BPDATA, BPDATA, BPDATA];

/// 饱和度 -2..+2。
pub const SATURATION_REGS: [[u8; 5]; 5] = [
    [0x00, 0x02, 0x03, 0x28, 0x28],
    [0x00, 0x02, 0x03, 0x38, 0x38],
    [0x00, 0x02, 0x03, 0x48, 0x48],
    [0x00, 0x02, 0x03, 0x58, 0x58],
    [0x00, 0x02, 0x03, 0x68, 0x68],
];

pub const SATURATION_HEADER: [u8; 5] = [BPADDR, BPDATA, BPADDR, BPDATA, BPDATA];

/// AGC gain table（自动增益控制查表，由用户高级 API 选用）。
#[allow(dead_code)]
pub const AGC_GAIN_TBL: [u8; 31] = [
    0x00, 0x10, 0x18, 0x30, 0x34, 0x38, 0x3C, 0x70, 0x72, 0x74, 0x76, 0x78, 0x7A, 0x7C, 0x7E, 0xF0,
    0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9, 0xFA, 0xFB, 0xFC, 0xFD, 0xFE, 0xFF,
];
