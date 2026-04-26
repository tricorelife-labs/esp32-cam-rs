/// 摄像头输出像素格式。
///
/// 不是所有传感器都支持所有格式 — 调用 `set_format` 可能返回 `Err`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PixelFormat {
    /// 16-bit 每像素，RGB 5-6-5 排列。最通用，几乎所有传感器都支持。
    Rgb565,

    /// 16-bit 每像素 YUV422（YUYV 排列）。
    Yuv422,

    /// JPEG 字节流。仅部分传感器支持硬件 JPEG（OV2640 / OV5640 等）。
    /// 对不支持的传感器返回 `Err`，需要在 MCU 上做软件 JPEG 编码。
    Jpeg,

    /// 8-bit 灰度（仅亮度通道）。
    Grayscale,

    /// 8-bit 拜耳格式 RAW 数据。
    Raw8,

    /// 10-bit 拜耳格式 RAW 数据。
    Raw10,
}

impl PixelFormat {
    /// 返回此格式每像素占用的平均字节数。JPEG 因为是变长的返回 0。
    pub const fn bytes_per_pixel(self) -> u8 {
        match self {
            Self::Rgb565 | Self::Yuv422 => 2,
            Self::Grayscale | Self::Raw8 => 1,
            Self::Raw10 => 2,
            Self::Jpeg => 0,
        }
    }

    pub const fn is_compressed(self) -> bool {
        matches!(self, Self::Jpeg)
    }
}
