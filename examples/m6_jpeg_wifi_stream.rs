//! # M6 — JPEG + WiFi 推流
//!
//! ## 验证目标
//!
//! 把 M5 的 RGB565 帧用 OV2640 硬件 JPEG 输出，通过 WiFi 推流到 PC，
//! 浏览器实时显示视频流。这是项目的最终成就点。
//!
//! ## 验证通过标准
//!
//! - 浏览器 `http://localhost:8080/stream` 看到实时视频
//! - 帧率 ≥ 5 fps（QVGA），≤ 500ms 延迟
//! - 连续运行 10 分钟不崩溃 / 不丢帧
//!
//! ## 协议：VCAM
//!
//! 复用 voice-agent-mcp 的 VCAM 协议（轻量级单向 TCP 视频流）：
//!
//! ```text
//! 握手（一次）：
//!   Magic "VCAM" (4) + id_len (1) + id (≤64) + w/h (4) + fps (1) + fmt (1)
//!
//! 每帧：
//!   frame_len (u32 LE, 4) + jpeg_data (N)
//! ```
//!
//! PC 端 `tools/pc_video_proxy.rs` 接收 VCAM 流，转成 MJPEG over HTTP。
//!
//! ## 优化要点
//!
//! - JPEG 直接由 OV2640 硬件输出（设 `set_format(PixelFormat::Jpeg)`）
//! - 帧缓冲在 PSRAM，TCP 发送时零拷贝（直接 `socket.write_all(jpeg_buf)`）
//! - WiFi 任务和 capture 任务分离，用 `embassy_sync::Channel` 传递帧

#![no_std]
#![no_main]

// TODO(M6): 实现需要 esp-radio (WiFi) + voice-agent-mcp 的 camera_client.rs

fn main() {}
