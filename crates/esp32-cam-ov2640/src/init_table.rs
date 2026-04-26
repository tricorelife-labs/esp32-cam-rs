//! OV2640 初始化寄存器序列。
//!
//! ⚠️ **TODO（M3 阶段）**：从 [espressif/esp32-camera] 拷贝完整的初始化表。
//!
//! 来源：
//! - <https://github.com/espressif/esp32-camera/blob/master/sensors/ov2640.c>
//! - 文件中的 `ov2640_settings_uxga`, `ov2640_settings_jpeg` 等表
//!
//! 拷贝时需要做的事：
//! 1. 把每个 `{0xFF, 0x00}, {reg, val}, {ENDMARKER, 0}` 转成 Rust 的 `&[(u8, u8)]`
//! 2. 在文件头保留 Apache-2.0 的版权声明（已在下方）
//! 3. 用 `cargo test` 验证无语法错误
//!
//! Initialization sequence adapted from espressif/esp32-camera (Apache-2.0).
//! Original: <https://github.com/espressif/esp32-camera/blob/master/sensors/ov2640.c>
//!
//! Copyright 2010-2024 Espressif Systems (Shanghai) PTE LTD
//! SPDX-License-Identifier: Apache-2.0

#![allow(dead_code)]

use esp32_cam_traits::{Framesize, PixelFormat};

use crate::regs::*;

/// 默认上电序列：进入 UXGA + RGB565 状态，所有 PLL/DSP 模块就绪。
///
/// 占位：实际寄存器表需要从上游拷贝（约 200 行）。
pub const DEFAULT_REGS: &[(u8, u8)] = &[
    // ====================== Sensor Bank ======================
    (REG_BANK_SEL, BANK_SENSOR),
    (REG_COM7, COM7_SRST),                   // 软复位
    // 等待 ≥1ms 后继续（驱动在调用前已经 reset 过一次，这里冗余）

    // TODO: 完整序列待 M3 阶段从 espressif/esp32-camera 移植。
    //
    // 关键设置示例（不完整，仅示意结构）：
    // (REG_CLKRC, 0x80),                    // PCLK = XCLK / 2
    // (REG_COM2, 0x02),                     // 输出驱动能力
    // (REG_REG04, 0x28),                    // 镜像
    // (REG_COM8, 0xE5),                     // AGC + AEC + AWB on
    // (REG_COM10, 0x00),                    // PCLK 极性
    // ...

    // ====================== DSP Bank ======================
    (REG_BANK_SEL, BANK_DSP),
    // (REG_RESET, RESET_DVP),                  // 复位 DVP
    // (REG_HSIZE8, 0xC8),                       // UXGA H size = 1600
    // (REG_VSIZE8, 0x96),                       // UXGA V size = 1200
    // (REG_CTRL2, 0x1D),
    // (REG_CTRL3, 0x80),
    // (REG_R_DVP_SP, 0x04),                     // PCLK 分频
    // (REG_IMAGE_MODE, IMAGE_MODE_RGB565),     // 默认 RGB565
    // (REG_RESET, 0x00),                        // 解除复位
    // ...
];

/// 根据 framesize 返回需要写入的寄存器序列（修改 DSP bank 的 HSIZE/VSIZE/Zoom 等）。
///
/// TODO: 移植 ov2640_set_framesize 的完整逻辑。
pub fn framesize_regs(_fs: Framesize) -> &'static [(u8, u8)] {
    &[]
}

/// 根据像素格式返回需要写入的寄存器序列（修改 IMAGE_MODE 等）。
///
/// TODO: 移植 ov2640_set_pixformat 的完整逻辑。
pub fn format_regs(fmt: PixelFormat) -> &'static [(u8, u8)] {
    match fmt {
        PixelFormat::Rgb565 => &[
            (REG_BANK_SEL, BANK_DSP),
            (REG_RESET, RESET_DVP),
            (REG_IMAGE_MODE, IMAGE_MODE_RGB565 | IMAGE_MODE_BYTE_SWAP),
            (REG_RESET, 0x00),
        ],
        PixelFormat::Yuv422 => &[
            (REG_BANK_SEL, BANK_DSP),
            (REG_RESET, RESET_DVP),
            (REG_IMAGE_MODE, IMAGE_MODE_YUV422),
            (REG_RESET, 0x00),
        ],
        PixelFormat::Jpeg => &[
            (REG_BANK_SEL, BANK_DSP),
            (REG_RESET, RESET_DVP),
            (REG_IMAGE_MODE, IMAGE_MODE_JPEG),
            (REG_RESET, 0x00),
        ],
        PixelFormat::Grayscale => &[
            (REG_BANK_SEL, BANK_DSP),
            (REG_RESET, RESET_DVP),
            (REG_IMAGE_MODE, IMAGE_MODE_YUV422), // OV2640 通过 YUV422 取 Y 通道实现
            (REG_RESET, 0x00),
        ],
        PixelFormat::Raw8 => &[
            (REG_BANK_SEL, BANK_DSP),
            (REG_RESET, RESET_DVP),
            (REG_IMAGE_MODE, IMAGE_MODE_RAW),
            (REG_RESET, 0x00),
        ],
        PixelFormat::Raw10 => &[], // 不支持
        _ => &[], // 未知格式：返回空（driver 已在 set_format 里拒绝）
    }
}
