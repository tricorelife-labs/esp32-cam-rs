//! PSRAM 帧缓冲分配。
//!
//! 摄像头采集需要大块连续内存（QVGA RGB565 = 150KB，VGA = 600KB），
//! 必须放在 PSRAM。esp-hal 通过 `esp_alloc::psram_allocator!` 暴露 PSRAM。
//!
//! TODO(M5): 实现实际的 PSRAM 分配 + DMA 描述符链构造。
//!
//! ESP32-S3 GDMA 描述符要求：
//! - 每个描述符最大传输 4092 字节
//! - 描述符必须放在 SRAM（不能在 PSRAM）
//! - 数据缓冲可以放 PSRAM，但需要 cache-aligned (32 字节对齐)

#[derive(Debug)]
pub enum AllocError {
    PsramNotAvailable,
    OutOfMemory,
    AlignmentError,
}

/// 分配一个对齐到 cache line（32 字节）的 PSRAM 缓冲。
///
/// TODO(M5): 实际实现。
pub fn alloc_frame_buffer(_size: usize) -> Result<&'static mut [u8], AllocError> {
    Err(AllocError::PsramNotAvailable)
}
