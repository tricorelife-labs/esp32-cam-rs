/// 标准摄像头分辨率枚举。
///
/// 不是所有传感器都支持所有分辨率（例如 OV7670 最大 VGA，OV5640 可达 QSXGA）。
/// `set_framesize` 会返回实际生效的分辨率（可能 fallback 到最近的支持值）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Framesize {
    QQVGA, //  160 × 120
    QCIF,  //  176 × 144
    HQVGA, //  240 × 176
    QVGA,  //  320 × 240
    CIF,   //  400 × 296
    HVGA,  //  480 × 320
    VGA,   //  640 × 480
    SVGA,  //  800 × 600
    XGA,   // 1024 × 768
    HD,    // 1280 × 720
    SXGA,  // 1280 × 1024
    UXGA,  // 1600 × 1200
    QXGA,  // 2048 × 1536  (3MP+ 才支持)
    QSXGA, // 2592 × 1944  (5MP only)
}

impl Framesize {
    /// 返回 (width, height)。
    pub const fn dims(self) -> (u16, u16) {
        match self {
            Self::QQVGA => (160, 120),
            Self::QCIF => (176, 144),
            Self::HQVGA => (240, 176),
            Self::QVGA => (320, 240),
            Self::CIF => (400, 296),
            Self::HVGA => (480, 320),
            Self::VGA => (640, 480),
            Self::SVGA => (800, 600),
            Self::XGA => (1024, 768),
            Self::HD => (1280, 720),
            Self::SXGA => (1280, 1024),
            Self::UXGA => (1600, 1200),
            Self::QXGA => (2048, 1536),
            Self::QSXGA => (2592, 1944),
        }
    }

    pub const fn width(self) -> u16 {
        self.dims().0
    }
    pub const fn height(self) -> u16 {
        self.dims().1
    }

    /// 总像素数。
    pub const fn pixels(self) -> u32 {
        let (w, h) = self.dims();
        (w as u32) * (h as u32)
    }
}

/// 任意分辨率（用于不在标准枚举里的传感器）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {
    pub width: u16,
    pub height: u16,
}

impl Resolution {
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }
    pub const fn pixels(self) -> u32 {
        (self.width as u32) * (self.height as u32)
    }
}

impl From<Framesize> for Resolution {
    fn from(fs: Framesize) -> Self {
        let (w, h) = fs.dims();
        Self::new(w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dims_correct() {
        assert_eq!(Framesize::QVGA.dims(), (320, 240));
        assert_eq!(Framesize::VGA.dims(), (640, 480));
        assert_eq!(Framesize::UXGA.dims(), (1600, 1200));
        assert_eq!(Framesize::QSXGA.dims(), (2592, 1944));
    }

    #[test]
    fn pixel_count() {
        assert_eq!(Framesize::QVGA.pixels(), 320 * 240);
        assert_eq!(Framesize::VGA.pixels(), 640 * 480);
        assert_eq!(Framesize::UXGA.pixels(), 1600 * 1200);
    }

    #[test]
    fn from_framesize() {
        let r: Resolution = Framesize::QVGA.into();
        assert_eq!(r, Resolution::new(320, 240));
        assert_eq!(r.pixels(), 76_800);
    }

    #[test]
    fn frame_buffer_size_qvga_rgb565() {
        // 验证设计意图：QVGA RGB565 帧缓冲恰好 150 KB
        let pixels = Framesize::QVGA.pixels();
        assert_eq!(pixels * 2, 153_600);
    }
}
