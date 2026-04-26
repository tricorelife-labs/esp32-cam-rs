//! XCLK 时钟生成 —— 通过 ESP32-S3 的 LEDC 外设输出 24MHz 方波给摄像头。
//!
//! 摄像头需要外部主时钟（OV2640 推荐 24MHz，范围 6–48MHz）。
//! ESP32-S3 没有专用的时钟输出引脚，借用 LEDC（PWM）实现：
//! - LEDC 时钟源选 `LEDC_USE_APB_CLK`（80MHz）
//! - 频率配 24MHz，占空比 50%

use core::marker::PhantomData;

#[derive(Clone, Copy, Debug)]
pub struct XclkConfig {
    pub frequency_hz: u32,
    pub gpio_num: u8,
}

impl Default for XclkConfig {
    fn default() -> Self {
        Self {
            frequency_hz: 24_000_000,
            gpio_num: 15, // ESP32-S3-EYE 默认
        }
    }
}

pub struct Xclk<'d> {
    _ph: PhantomData<&'d ()>,
}

impl<'d> Xclk<'d> {
    /// 启动 XCLK 输出。
    ///
    /// TODO(M2): 实现真正的 LEDC 配置。
    /// 参考 esp-hal::ledc::LSChannel 用法。
    pub fn start(_config: XclkConfig) -> Result<Self, &'static str> {
        Err("M2 not yet implemented")
    }

    pub fn stop(self) {}
}
