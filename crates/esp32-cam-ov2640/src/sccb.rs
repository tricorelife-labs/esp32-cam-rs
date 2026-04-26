//! SCCB（Serial Camera Control Bus）协议层。
//!
//! SCCB 与 I²C 在大多数情况下兼容，但有两点差异：
//! 1. SCCB 不支持「重复起始（restart）」—— 一些早期 OmniVision 传感器要求
//!    读时序为「写寄存器地址 → STOP → START → 读」，而不是 I²C 的「写地址 → RS → 读」。
//! 2. SCCB 默认无 ACK 检查（OV2640 实际有，OV7670 没有）。
//!
//! OV2640 在 ESP32-S3 / Arduino 等主流平台上用标准 I²C 即可正常工作。
//! 这里直接使用 `embedded-hal::i2c::I2c` trait。

use embedded_hal::i2c::I2c;

/// 写一个字节到指定寄存器。
pub fn write_reg<I: I2c>(i2c: &mut I, addr: u8, reg: u8, val: u8) -> Result<(), I::Error> {
    i2c.write(addr, &[reg, val])
}

/// 读一个字节寄存器。
///
/// 标准 I²C 的「写寄存器地址 + 重复起始 + 读」方式。
pub fn read_reg<I: I2c>(i2c: &mut I, addr: u8, reg: u8) -> Result<u8, I::Error> {
    let mut buf = [0u8; 1];
    i2c.write_read(addr, &[reg], &mut buf)?;
    Ok(buf[0])
}

/// 替代实现：write + stop + read（适用于某些不支持 restart 的 SCCB 主机）。
#[allow(dead_code)]
pub fn read_reg_split<I: I2c>(i2c: &mut I, addr: u8, reg: u8) -> Result<u8, I::Error> {
    i2c.write(addr, &[reg])?;
    let mut buf = [0u8; 1];
    i2c.read(addr, &mut buf)?;
    Ok(buf[0])
}
