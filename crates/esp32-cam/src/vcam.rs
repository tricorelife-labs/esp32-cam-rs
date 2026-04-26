//! VCAM 协议 —— 轻量级单向视频流协议。
//!
//! 移植自 [voice-agent-mcp/firmware/esp32-iot-device/src/camera_client.rs]
//! 的协议层部分（不含具体硬件初始化代码）。
//!
//! # 协议格式
//!
//! ## 握手（一次性，client → server）
//!
//! | 字段 | 字节数 | 说明 |
//! |------|-------|------|
//! | `magic`     | 4      | `b"VCAM"` |
//! | `id_len`    | 1      | device_id 长度（≤ 64）|
//! | `device_id` | N      | UTF-8 字符串 |
//! | `width`     | 2      | u16 LE |
//! | `height`    | 2      | u16 LE |
//! | `fps`       | 1      | 目标帧率 |
//! | `format`    | 1      | 0 = JPEG |
//!
//! 总长 ≤ 75 字节。
//!
//! ## 帧数据（持续，client → server）
//!
//! | 字段 | 字节数 | 说明 |
//! |------|-------|------|
//! | `frame_len` | 4 | u32 LE |
//! | `frame_data` | N | JPEG 字节流 |

#![allow(dead_code)]

/// 协议魔数。
pub const MAGIC: &[u8; 4] = b"VCAM";

/// 默认服务端端口。
pub const DEFAULT_PORT: u16 = 8766;

/// 像素格式标记。
pub mod format {
    pub const JPEG: u8 = 0;
    pub const RGB565: u8 = 1;
    pub const YUV422: u8 = 2;
}

/// VCAM 客户端配置。
#[derive(Clone, Copy)]
pub struct VcamConfig {
    pub device_id: &'static str,
    pub width: u16,
    pub height: u16,
    pub fps: u8,
    pub format: u8,
    pub gateway_host: &'static str,
    pub gateway_port: u16,
}

impl VcamConfig {
    /// QVGA 10fps JPEG 默认配置（适合 ESP32 + OV2640）。
    pub const fn default_qvga() -> Self {
        Self {
            device_id: "esp32-cam-01",
            width: 320,
            height: 240,
            fps: 10,
            format: format::JPEG,
            gateway_host: "192.168.1.100",
            gateway_port: DEFAULT_PORT,
        }
    }

    /// VGA 15fps JPEG 配置（ESP32-S3 推荐）。
    pub const fn default_vga() -> Self {
        Self {
            device_id: "esp32s3-cam-01",
            width: 640,
            height: 480,
            fps: 15,
            format: format::JPEG,
            gateway_host: "192.168.1.100",
            gateway_port: DEFAULT_PORT,
        }
    }
}

/// 把握手帧序列化到栈分配的 75 字节缓冲。返回实际写入的字节数。
///
/// # Panics
///
/// `device_id.len()` ≥ 64 时只取前 64 字节，不会 panic。
pub fn build_handshake(config: &VcamConfig, buf: &mut [u8; 75]) -> usize {
    let id_bytes = config.device_id.as_bytes();
    let id_len = id_bytes.len().min(64);

    let mut pos = 0;

    // Magic (4 bytes)
    buf[pos..pos + 4].copy_from_slice(MAGIC);
    pos += 4;

    // Device ID length (1 byte)
    buf[pos] = id_len as u8;
    pos += 1;

    // Device ID (N bytes)
    buf[pos..pos + id_len].copy_from_slice(&id_bytes[..id_len]);
    pos += id_len;

    // Width (u16 LE)
    let w_bytes = config.width.to_le_bytes();
    buf[pos] = w_bytes[0];
    buf[pos + 1] = w_bytes[1];
    pos += 2;

    // Height (u16 LE)
    let h_bytes = config.height.to_le_bytes();
    buf[pos] = h_bytes[0];
    buf[pos + 1] = h_bytes[1];
    pos += 2;

    // FPS (1 byte)
    buf[pos] = config.fps;
    pos += 1;

    // Format (1 byte)
    buf[pos] = config.format;
    pos += 1;

    pos
}

/// 把帧长度（u32 LE）序列化到 4 字节数组。
pub fn build_frame_header(frame_len: usize) -> [u8; 4] {
    (frame_len as u32).to_le_bytes()
}

/// 给 MQTT / 服务发现广播用的传感器能力描述（静态 JSON 字符串）。
pub fn capability_json(config: &VcamConfig) -> &'static str {
    match (config.width, config.height, config.fps) {
        (320, 240, 10) => {
            r#"{"name":"camera","type":"video","width":320,"height":240,"fps":10,"format":"jpeg","description":"OV2640 QVGA"}"#
        }
        (640, 480, 15) => {
            r#"{"name":"camera","type":"video","width":640,"height":480,"fps":15,"format":"jpeg","description":"OV2640 VGA"}"#
        }
        _ => r#"{"name":"camera","type":"video","format":"jpeg"}"#,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_qvga() {
        let cfg = VcamConfig::default_qvga();
        let mut buf = [0u8; 75];
        let n = build_handshake(&cfg, &mut buf);

        // Magic
        assert_eq!(&buf[0..4], b"VCAM");
        // id_len
        assert_eq!(buf[4], 12); // "esp32-cam-01"
                                // id
        assert_eq!(&buf[5..17], b"esp32-cam-01");
        // width = 320 = 0x140 LE = 0x40, 0x01
        assert_eq!(buf[17], 0x40);
        assert_eq!(buf[18], 0x01);
        // height = 240 = 0xF0 LE = 0xF0, 0x00
        assert_eq!(buf[19], 0xF0);
        assert_eq!(buf[20], 0x00);
        // fps = 10
        assert_eq!(buf[21], 10);
        // format = 0 (JPEG)
        assert_eq!(buf[22], 0);

        assert_eq!(n, 23);
    }

    #[test]
    fn frame_header_le() {
        let h = build_frame_header(0x12345678);
        assert_eq!(h, [0x78, 0x56, 0x34, 0x12]);
    }

    #[test]
    fn id_truncation() {
        // 65 字节的 id 应该被截断到 64 字节
        let mut cfg = VcamConfig::default_qvga();
        // 用静态 64+ 字节字符串
        cfg.device_id = "0123456789012345678901234567890123456789012345678901234567890123EXTRA";
        let mut buf = [0u8; 75];
        let n = build_handshake(&cfg, &mut buf);
        assert_eq!(buf[4], 64); // 截断到 64
        assert_eq!(n, 4 + 1 + 64 + 2 + 2 + 1 + 1); // = 75
    }
}
