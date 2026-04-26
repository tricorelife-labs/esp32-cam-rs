//! OV2640 寄存器地址 + 位掩码常量。
//!
//! 命名与上游 [espressif/esp32-camera/sensors/private_include/ov2640_regs.h]
//! 一致（不加 `REG_` 前缀），方便对照寄存器表数据。
//!
//! 寄存器表来源：OpenMV 项目（MIT 许可）+ Espressif 移植（Apache-2.0）。
//!
//! [espressif/esp32-camera/sensors/private_include/ov2640_regs.h]:
//! https://github.com/espressif/esp32-camera/blob/master/sensors/private_include/ov2640_regs.h

#![allow(dead_code, non_upper_case_globals)]

// =============================================================================
// DSP register bank (BANK_SEL = 0x00)
// =============================================================================

pub const R_BYPASS: u8 = 0x05;
pub const QS: u8 = 0x44;
pub const CTRLI: u8 = 0x50;
pub const HSIZE: u8 = 0x51;
pub const VSIZE: u8 = 0x52;
pub const XOFFL: u8 = 0x53;
pub const YOFFL: u8 = 0x54;
pub const VHYX: u8 = 0x55;
pub const DPRP: u8 = 0x56;
pub const TEST: u8 = 0x57;
pub const ZMOW: u8 = 0x5A;
pub const ZMOH: u8 = 0x5B;
pub const ZMHH: u8 = 0x5C;
pub const BPADDR: u8 = 0x7C;
pub const BPDATA: u8 = 0x7D;
pub const CTRL2: u8 = 0x86;
pub const CTRL3: u8 = 0x87;
pub const SIZEL: u8 = 0x8C;
pub const HSIZE8: u8 = 0xC0;
pub const VSIZE8: u8 = 0xC1;
pub const CTRL0: u8 = 0xC2;
pub const CTRL1: u8 = 0xC3;
pub const R_DVP_SP: u8 = 0xD3;
pub const IMAGE_MODE: u8 = 0xDA;
pub const RESET: u8 = 0xE0;
pub const MS_SP: u8 = 0xF0;
pub const SS_ID: u8 = 0xF7;
pub const MC_BIST: u8 = 0xF9;
pub const MC_AL: u8 = 0xFA;
pub const MC_AH: u8 = 0xFB;
pub const MC_D: u8 = 0xFC;
pub const P_CMD: u8 = 0xFD;
pub const P_STATUS: u8 = 0xFE;

// CTRLI 位
pub const CTRLI_LP_DP: u8 = 0x80;
pub const CTRLI_ROUND: u8 = 0x40;

// CTRL0 位
pub const CTRL0_AEC_EN: u8 = 0x80;
pub const CTRL0_AEC_SEL: u8 = 0x40;
pub const CTRL0_STAT_SEL: u8 = 0x20;
pub const CTRL0_VFIRST: u8 = 0x10;
pub const CTRL0_YUV422: u8 = 0x08;
pub const CTRL0_YUV_EN: u8 = 0x04;
pub const CTRL0_RGB_EN: u8 = 0x02;
pub const CTRL0_RAW_EN: u8 = 0x01;

// CTRL2 位
pub const CTRL2_DCW_EN: u8 = 0x20;
pub const CTRL2_SDE_EN: u8 = 0x10;
pub const CTRL2_UV_ADJ_EN: u8 = 0x08;
pub const CTRL2_UV_AVG_EN: u8 = 0x04;
pub const CTRL2_CMX_EN: u8 = 0x01;

// CTRL3 位
pub const CTRL3_BPC_EN: u8 = 0x80;
pub const CTRL3_WPC_EN: u8 = 0x40;

pub const R_DVP_SP_AUTO_MODE: u8 = 0x80;

pub const R_BYPASS_DSP_EN: u8 = 0x00;
pub const R_BYPASS_DSP_BYPAS: u8 = 0x01;

// IMAGE_MODE 位
pub const IMAGE_MODE_Y8_DVP_EN: u8 = 0x40;
pub const IMAGE_MODE_JPEG_EN: u8 = 0x10;
pub const IMAGE_MODE_YUV422: u8 = 0x00;
pub const IMAGE_MODE_RAW10: u8 = 0x04;
pub const IMAGE_MODE_RGB565: u8 = 0x08;
pub const IMAGE_MODE_HREF_VSYNC: u8 = 0x02;
pub const IMAGE_MODE_LBYTE_FIRST: u8 = 0x01;

// RESET 位
pub const RESET_MICROC: u8 = 0x40;
pub const RESET_SCCB: u8 = 0x20;
pub const RESET_JPEG: u8 = 0x10;
pub const RESET_DVP: u8 = 0x04;
pub const RESET_IPU: u8 = 0x02;
pub const RESET_CIF: u8 = 0x01;

// MC_BIST 位
pub const MC_BIST_RESET: u8 = 0x80;
pub const MC_BIST_BOOT_ROM_SEL: u8 = 0x40;
pub const MC_BIST_12KB_SEL: u8 = 0x20;
pub const MC_BIST_12KB_MASK: u8 = 0x30;
pub const MC_BIST_512KB_SEL: u8 = 0x08;
pub const MC_BIST_512KB_MASK: u8 = 0x0C;
pub const MC_BIST_BUSY_BIT_R: u8 = 0x02;
pub const MC_BIST_MC_RES_ONE_SH_W: u8 = 0x02;
pub const MC_BIST_LAUNCH: u8 = 0x01;

pub const BANK_SEL: u8 = 0xFF;

// Bank 切换值
pub const BANK_DSP: u8 = 0x00;
pub const BANK_SENSOR: u8 = 0x01;

// =============================================================================
// Sensor register bank (BANK_SEL = 0x01)
// =============================================================================

pub const GAIN: u8 = 0x00;
pub const COM1: u8 = 0x03;
pub const REG04: u8 = 0x04;
pub const REG08: u8 = 0x08;
pub const COM2: u8 = 0x09;
pub const REG_PID: u8 = 0x0A;
pub const REG_VER: u8 = 0x0B;
pub const COM3: u8 = 0x0C;
pub const COM4: u8 = 0x0D;
pub const AEC: u8 = 0x10;
pub const CLKRC: u8 = 0x11;
pub const COM7: u8 = 0x12;
pub const COM8: u8 = 0x13;
pub const COM9: u8 = 0x14;
pub const COM10: u8 = 0x15;
pub const HSTART: u8 = 0x17;
pub const HSTOP: u8 = 0x18;
pub const VSTART: u8 = 0x19;
pub const VSTOP: u8 = 0x1A;
pub const REG_MIDH: u8 = 0x1C;
pub const REG_MIDL: u8 = 0x1D;
pub const AEW: u8 = 0x24;
pub const AEB: u8 = 0x25;
pub const VV: u8 = 0x26;
pub const REG2A: u8 = 0x2A;
pub const FRARL: u8 = 0x2B;
pub const ADDVSL: u8 = 0x2D;
pub const ADDVSH: u8 = 0x2E;
pub const YAVG: u8 = 0x2F;
pub const HSDY: u8 = 0x30;
pub const HEDY: u8 = 0x31;
pub const REG32: u8 = 0x32;
pub const ARCOM2: u8 = 0x34;
pub const REG45: u8 = 0x45;
pub const FLL: u8 = 0x46;
pub const FLH: u8 = 0x47;
pub const COM19: u8 = 0x48;
pub const ZOOMS: u8 = 0x49;
pub const COM22: u8 = 0x4B;
pub const COM25: u8 = 0x4E;
pub const BD50: u8 = 0x4F;
pub const BD60: u8 = 0x50;
pub const REG5D: u8 = 0x5D;
pub const REG5E: u8 = 0x5E;
pub const REG5F: u8 = 0x5F;
pub const REG60: u8 = 0x60;
pub const HISTO_LOW: u8 = 0x61;
pub const HISTO_HIGH: u8 = 0x62;

// REG04 位
pub const REG04_DEFAULT: u8 = 0x28;
pub const REG04_HFLIP_IMG: u8 = 0x80;
pub const REG04_VFLIP_IMG: u8 = 0x40;
pub const REG04_VREF_EN: u8 = 0x10;
pub const REG04_HREF_EN: u8 = 0x08;
pub const fn reg04_set(x: u8) -> u8 {
    REG04_DEFAULT | x
}

// COM2 位
pub const COM2_STDBY: u8 = 0x10;
pub const COM2_OUT_DRIVE_1X: u8 = 0x00;
pub const COM2_OUT_DRIVE_2X: u8 = 0x01;
pub const COM2_OUT_DRIVE_3X: u8 = 0x02;
pub const COM2_OUT_DRIVE_4X: u8 = 0x03;

// COM3 位
pub const COM3_DEFAULT: u8 = 0x38;
pub const COM3_BAND_50HZ: u8 = 0x04;
pub const COM3_BAND_60HZ: u8 = 0x00;
pub const COM3_BAND_AUTO: u8 = 0x02;

// COM7 位
pub const COM7_SRST: u8 = 0x80;
pub const COM7_RES_UXGA: u8 = 0x00;
pub const COM7_RES_SVGA: u8 = 0x40;
pub const COM7_RES_CIF: u8 = 0x20;
pub const COM7_ZOOM_EN: u8 = 0x04;
pub const COM7_COLOR_BAR: u8 = 0x02;

// COM8 位
pub const COM8_DEFAULT: u8 = 0xC0;
pub const COM8_BNDF_EN: u8 = 0x20;
pub const COM8_AGC_EN: u8 = 0x04;
pub const COM8_AEC_EN: u8 = 0x01;

// COM9 位
pub const COM9_DEFAULT: u8 = 0x08;
pub const COM9_AGC_GAIN_2X: u8 = 0x00;
pub const COM9_AGC_GAIN_4X: u8 = 0x01;
pub const COM9_AGC_GAIN_8X: u8 = 0x02;
pub const COM9_AGC_GAIN_16X: u8 = 0x03;
pub const COM9_AGC_GAIN_32X: u8 = 0x04;
pub const COM9_AGC_GAIN_64X: u8 = 0x05;
pub const COM9_AGC_GAIN_128X: u8 = 0x06;
pub const fn com9_agc_set(x: u8) -> u8 {
    COM9_DEFAULT | (x << 5)
}

// COM10 位
pub const COM10_HREF_EN: u8 = 0x80;
pub const COM10_HSYNC_EN: u8 = 0x40;
pub const COM10_PCLK_FREE: u8 = 0x20;
pub const COM10_PCLK_EDGE: u8 = 0x10;
pub const COM10_HREF_NEG: u8 = 0x08;
pub const COM10_VSYNC_NEG: u8 = 0x02;
pub const COM10_HSYNC_NEG: u8 = 0x01;

// CTRL1 位
pub const CTRL1_AWB: u8 = 0x08;

// VV 位
pub const fn vv_agc_th_set(h: u8, l: u8) -> u8 {
    (h << 4) | (l & 0x0F)
}

// REG32 值（按分辨率）
pub const REG32_UXGA: u8 = 0x36;
pub const REG32_SVGA: u8 = 0x09;
pub const REG32_CIF: u8 = 0x89;

// CLKRC
pub const CLKRC_2X: u8 = 0x80;
pub const CLKRC_2X_UXGA: u8 = 0x01 | CLKRC_2X;
pub const CLKRC_2X_SVGA: u8 = CLKRC_2X;
pub const CLKRC_2X_CIF: u8 = CLKRC_2X;
