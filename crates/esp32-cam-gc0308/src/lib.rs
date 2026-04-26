//! GC0308 driver — **STUB**.
//!
//! 国产（GalaxyCore）VGA 摄像头，低成本。计划在 P4 阶段实现 ——
//! 这是验证 trait 抽象**跨厂商**通用性的关键节点。
//!
//! - I²C 地址：`0x21`
//! - 寄存器宽度：8-bit
//! - 芯片 ID 寄存器：`0x00` → 应当 = `0x9B`

#![no_std]

use embedded_hal::i2c::I2c;
use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat, Resolution, SensorInfo, SensorKind};

pub const I2C_ADDR: u8 = 0x21;
pub const CHIP_ID: u8 = 0x9B;

pub fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
    let mut buf = [0u8; 1];
    i2c.write_read(I2C_ADDR, &[0x00], &mut buf)?;
    Ok(buf[0] == CHIP_ID)
}

pub struct Gc0308<I2C> {
    _i2c: I2C,
}

#[derive(Debug)]
pub enum Error<E: core::fmt::Debug> {
    I2c(E),
    NotImplemented,
}

impl<I2C: I2c> Gc0308<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    pub const fn new(i2c: I2C) -> Self {
        Self { _i2c: i2c }
    }
}

impl<I2C: I2c> CameraSensor for Gc0308<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    type Error = Error<I2C::Error>;

    fn info(&self) -> SensorInfo {
        SensorInfo {
            kind: SensorKind::Gc0308,
            name: "GC0308",
            vendor: "GalaxyCore",
            max_framesize: Framesize::VGA,
            i2c_address: I2C_ADDR,
            pid: CHIP_ID as u16,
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
