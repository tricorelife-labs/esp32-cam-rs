//! OV5640 driver — **STUB**.
//!
//! 5MP 摄像头，支持自动对焦（AF）。计划在 P2 阶段实现（OV2640 完整跑通后）。
//!
//! - I²C 地址：`0x3C`
//! - 寄存器宽度：**16-bit**（与 OV2640 不同！）
//! - PID 寄存器：`0x300A` (高), `0x300B` (低) → 应当 = `0x5640`

#![no_std]

use embedded_hal::i2c::I2c;
use esp32_cam_traits::{CameraSensor, Framesize, PixelFormat, Resolution, SensorInfo, SensorKind};

pub const I2C_ADDR: u8 = 0x3C;
pub const PRODUCT_ID: u16 = 0x5640;

pub fn probe<I: I2c>(i2c: &mut I) -> Result<bool, I::Error> {
    // OV5640 用 16-bit 寄存器地址，写法不同
    let mut buf = [0u8; 1];
    i2c.write_read(I2C_ADDR, &[0x30, 0x0A], &mut buf)?;
    let pid_h = buf[0];
    i2c.write_read(I2C_ADDR, &[0x30, 0x0B], &mut buf)?;
    let pid_l = buf[0];
    let pid = ((pid_h as u16) << 8) | (pid_l as u16);
    Ok(pid == PRODUCT_ID)
}

pub struct Ov5640<I2C> {
    _i2c: I2C,
}

#[derive(Debug)]
pub enum Error<E: core::fmt::Debug> {
    I2c(E),
    NotImplemented,
}

impl<I2C: I2c> Ov5640<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    pub const fn new(i2c: I2C) -> Self {
        Self { _i2c: i2c }
    }
}

impl<I2C: I2c> CameraSensor for Ov5640<I2C>
where
    I2C::Error: core::fmt::Debug,
{
    type Error = Error<I2C::Error>;

    fn info(&self) -> SensorInfo {
        SensorInfo {
            kind: SensorKind::Ov5640,
            name: "OV5640",
            vendor: "OmniVision",
            max_framesize: Framesize::QSXGA,
            i2c_address: I2C_ADDR,
            pid: PRODUCT_ID,
            supports_jpeg_hw: true,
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
