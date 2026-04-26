//! OV2640 寄存器地址 + 关键位掩码常量。
//!
//! Reference: OV2640 Software Application Notes (OmniVision)
//! 与 espressif/esp32-camera/sensors/private_include/ov2640_regs.h 对照。

#![allow(dead_code)]

// ─────────── Bank 切换寄存器（两个 bank 都有）───────────

/// 寄存器 0xFF：bank 选择寄存器
pub const REG_BANK_SEL: u8 = 0xFF;
/// DSP bank（默认，处理后图像配置）
pub const BANK_DSP: u8 = 0x00;
/// Sensor bank（CMOS 阵列原始配置）
pub const BANK_SENSOR: u8 = 0x01;

// ─────────── Sensor Bank (0xFF=0x01) ───────────

pub const REG_GAIN: u8 = 0x00;        // AGC 增益控制 [7:0]
pub const REG_COM1: u8 = 0x03;        // 公共控制 1
pub const REG_REG04: u8 = 0x04;       // 镜像 / 翻转
pub const REG_REG08: u8 = 0x08;       // 帧控制
pub const REG_COM2: u8 = 0x09;        // 公共控制 2 - 软掉电 / 输出驱动能力
pub const REG_SENSOR_PID: u8 = 0x0A;  // Product ID 高字节 (应当为 0x26)
pub const REG_SENSOR_VER: u8 = 0x0B;  // Product ID 低字节 (应当为 0x42)
pub const REG_COM3: u8 = 0x0C;
pub const REG_COM4: u8 = 0x0D;
pub const REG_AEC: u8 = 0x10;         // 自动曝光值
pub const REG_CLKRC: u8 = 0x11;       // 时钟分频 [5:0]
pub const REG_COM7: u8 = 0x12;        // 公共控制 7 - 复位 / 分辨率
pub const REG_COM8: u8 = 0x13;        // 公共控制 8 - 自动控制
pub const REG_COM9: u8 = 0x14;        // 公共控制 9 - AGC ceiling
pub const REG_COM10: u8 = 0x15;       // 公共控制 10 - PCLK 极性
pub const REG_HSTART: u8 = 0x17;
pub const REG_HSTOP: u8 = 0x18;
pub const REG_VSTART: u8 = 0x19;
pub const REG_VSTOP: u8 = 0x1A;
pub const REG_MIDH: u8 = 0x1C;        // 厂商 ID 高字节 (0x7F)
pub const REG_MIDL: u8 = 0x1D;        // 厂商 ID 低字节 (0xA2)
pub const REG_AEW: u8 = 0x24;
pub const REG_AEB: u8 = 0x25;
pub const REG_VV: u8 = 0x26;
pub const REG_REG2A: u8 = 0x2A;
pub const REG_FRARL: u8 = 0x2B;
pub const REG_ADDVSL: u8 = 0x2D;
pub const REG_ADDVSH: u8 = 0x2E;
pub const REG_YAVG: u8 = 0x2F;
pub const REG_HSDY: u8 = 0x30;
pub const REG_HEDY: u8 = 0x31;
pub const REG_REG32: u8 = 0x32;       // 像素时钟分频 / 输出格式
pub const REG_ARCOM2: u8 = 0x34;
pub const REG_REG45: u8 = 0x45;
pub const REG_FLL: u8 = 0x46;
pub const REG_FLH: u8 = 0x47;
pub const REG_COM19: u8 = 0x48;
pub const REG_ZOOMS: u8 = 0x49;
pub const REG_COM22: u8 = 0x4B;
pub const REG_COM25: u8 = 0x4E;
pub const REG_BD50: u8 = 0x4F;
pub const REG_BD60: u8 = 0x50;
pub const REG_REG5D: u8 = 0x5D;
pub const REG_REG5E: u8 = 0x5E;
pub const REG_REG5F: u8 = 0x5F;
pub const REG_REG60: u8 = 0x60;
pub const REG_HISTO_LOW: u8 = 0x61;
pub const REG_HISTO_HIGH: u8 = 0x62;

// COM7 (0x12) 位
pub const COM7_SRST: u8 = 0x80;       // 软复位
pub const COM7_RES_UXGA: u8 = 0x00;
pub const COM7_RES_SVGA: u8 = 0x40;
pub const COM7_RES_CIF: u8 = 0x20;
pub const COM7_ZOOM_EN: u8 = 0x04;
pub const COM7_COLOR_BAR: u8 = 0x02;

// CLKRC (0x11)
pub const CLKRC_DIVIDER_MASK: u8 = 0x3F;
pub const CLKRC_DOUBLE: u8 = 0x80;

// ─────────── DSP Bank (0xFF=0x00) ───────────

pub const REG_R_BYPASS: u8 = 0x05;    // DSP bypass
pub const REG_QS: u8 = 0x44;          // JPEG 量化值（影响压缩率）
pub const REG_CTRLI: u8 = 0x50;
pub const REG_HSIZE: u8 = 0x51;       // DVP 输出 H size
pub const REG_VSIZE: u8 = 0x52;
pub const REG_XOFFL: u8 = 0x53;
pub const REG_YOFFL: u8 = 0x54;
pub const REG_VHYX: u8 = 0x55;
pub const REG_DPRP: u8 = 0x56;
pub const REG_TEST: u8 = 0x57;
pub const REG_ZMOW: u8 = 0x5A;        // Zoom 输出宽度低字节
pub const REG_ZMOH: u8 = 0x5B;        // Zoom 输出高度低字节
pub const REG_ZMHH: u8 = 0x5C;        // Zoom 输出高字节
pub const REG_BPADDR: u8 = 0x7C;
pub const REG_BPDATA: u8 = 0x7D;
pub const REG_CTRL2: u8 = 0x86;
pub const REG_CTRL3: u8 = 0x87;
pub const REG_SIZEL: u8 = 0x8C;
pub const REG_HSIZE8: u8 = 0xC0;
pub const REG_VSIZE8: u8 = 0xC1;
pub const REG_CTRL0: u8 = 0xC2;
pub const REG_CTRL1: u8 = 0xC3;
pub const REG_R_DVP_SP: u8 = 0xD3;    // DVP PCLK 分频
pub const REG_IMAGE_MODE: u8 = 0xDA;  // 输出格式：YUV422 / RGB565 / JPEG
pub const REG_RESET: u8 = 0xE0;
pub const REG_MS_SP: u8 = 0xF0;
pub const REG_SS_ID: u8 = 0xF7;
pub const REG_SS_CTRL: u8 = 0xF8;
pub const REG_MC_BIST: u8 = 0xF9;
pub const REG_MC_AL: u8 = 0xFA;
pub const REG_MC_AH: u8 = 0xFB;
pub const REG_MC_D: u8 = 0xFC;
pub const REG_P_STATUS: u8 = 0xFE;

// IMAGE_MODE (0xDA) 位
pub const IMAGE_MODE_RGB565: u8 = 0x09;
pub const IMAGE_MODE_YUV422: u8 = 0x00;
pub const IMAGE_MODE_JPEG: u8 = 0x10;
pub const IMAGE_MODE_RAW: u8 = 0x08;
pub const IMAGE_MODE_BYTE_SWAP: u8 = 0x04;

// RESET (0xE0) 位
pub const RESET_DVP: u8 = 0x04;
pub const RESET_IPU: u8 = 0x02;
pub const RESET_CIF: u8 = 0x20;
pub const RESET_JPEG: u8 = 0x10;
pub const RESET_MICROC: u8 = 0x40;
