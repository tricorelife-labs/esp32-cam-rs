//! OV7670 driver — **STUB**.
//!
//! VGA 老牌摄像头，常用于教学。计划在 P3 阶段实现。
//!
//! - I²C 地址：`0x21`
//! - 寄存器宽度：8-bit
//! - PID 寄存器：`0x0A` (高), `0x0B` (低) → 应当 = `0x7673`
//! - **无硬件 JPEG**：必须用软件编码

#![no_std]

use embedded_hal::i2c::I2c;
use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat, Resolution, SensorInfo, SensorKind};

pub const I2C_ADDR: u8 = 0x21;
pub const PRODUCT_ID: u16 = 0x7673;

pub fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
    let mut buf = [0u8; 1];
    i2c.write_read(I2C_ADDR, &[0x0A], &mut buf)?;
    let pid_h = buf[0];
    i2c.write_read(I2C_ADDR, &[0x0B], &mut buf)?;
    let pid_l = buf[0];
    let pid = ((pid_h as u16) << 8) | (pid_l as u16);
    Ok(pid == PRODUCT_ID)
}

pub struct Ov7670<I2C> {
    _i2c: I2C,
}

#[derive(Debug)]
pub enum Error<E: core::fmt::Debug> {
    I2c(E),
    NotImplemented,
}

impl<I2C: I2c> Ov7670<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    pub const fn new(i2c: I2C) -> Self {
        Self { _i2c: i2c }
    }
}

impl<I2C: I2c> CameraSensor for Ov7670<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    type Error = Error<I2C::Error>;

    fn info(&self) -> SensorInfo {
        SensorInfo {
            kind: SensorKind::Ov7670,
            name: "OV7670",
            vendor: "OmniVision",
            max_framesize: Framesize::VGA,
            i2c_address: I2C_ADDR,
            pid: PRODUCT_ID,
            supports_jpeg_hw: false,
        }
    }

    fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
        crate::probe(i2c)
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        Err(Error::NotImplemented)
    }
    fn set_framesize(&mut self, _: Framesize) -> Result<Framesize, Self::Error> {
        Err(Error::NotImplemented)
    }
    fn set_format(&mut self, _: PixelFormat) -> Result<(), Self::Error> {
        Err(Error::NotImplemented)
    }
    fn current_resolution(&self) -> Resolution {
        Resolution::new(0, 0)
    }
    fn current_bytes_per_pixel(&self) -> u8 {
        0
    }
}
