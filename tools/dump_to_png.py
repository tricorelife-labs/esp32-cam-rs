#!/usr/bin/env python3
"""
dump_to_png.py — 从 ESP32 串口收 M5 阶段输出的 base64 帧，还原为 PNG。

用法：
    python3 dump_to_png.py /dev/ttyUSB0 [输出目录]

输出：每收一帧保存为 frame_NNNN.png
"""

import sys
import base64
import time
from pathlib import Path

try:
    import serial
except ImportError:
    sys.exit("请先安装 pyserial：pip install pyserial")

try:
    from PIL import Image
except ImportError:
    sys.exit("请先安装 Pillow：pip install Pillow")


WIDTH = 320
HEIGHT = 240
BAUD = 921_600

# QVGA RGB565：320×240×2 = 153_600 bytes


def rgb565_to_rgb888(buf: bytes) -> bytes:
    """RGB565 little-endian → RGB888 raw."""
    out = bytearray(WIDTH * HEIGHT * 3)
    for i in range(WIDTH * HEIGHT):
        lo = buf[i * 2]
        hi = buf[i * 2 + 1]
        word = (hi << 8) | lo
        r = (word >> 11) & 0x1F
        g = (word >> 5) & 0x3F
        b = word & 0x1F
        out[i * 3] = (r * 255) // 31
        out[i * 3 + 1] = (g * 255) // 63
        out[i * 3 + 2] = (b * 255) // 31
    return bytes(out)


def receive_frames(port: str, outdir: Path) -> None:
    outdir.mkdir(parents=True, exist_ok=True)
    print(f"打开串口 {port} @ {BAUD}")
    ser = serial.Serial(port, BAUD, timeout=10)
    frame_idx = 0
    buf_lines: list[bytes] = []
    in_frame = False

    while True:
        try:
            line = ser.readline()
        except KeyboardInterrupt:
            print("中断")
            return

        if b"---FRAME-BEGIN---" in line:
            in_frame = True
            buf_lines = []
            print(f"\n[{time.strftime('%H:%M:%S')}] 开始接收帧 {frame_idx}")
            continue

        if b"---FRAME-END---" in line:
            in_frame = False
            data_b64 = b"".join(buf_lines)
            try:
                rgb565 = base64.b64decode(data_b64)
            except Exception as e:
                print(f"  base64 解码失败: {e}")
                continue

            if len(rgb565) != WIDTH * HEIGHT * 2:
                print(f"  数据长度错: {len(rgb565)} != {WIDTH*HEIGHT*2}")
                continue

            rgb888 = rgb565_to_rgb888(rgb565)
            img = Image.frombytes("RGB", (WIDTH, HEIGHT), rgb888)
            outpath = outdir / f"frame_{frame_idx:04d}.png"
            img.save(outpath)
            print(f"  保存 → {outpath}")
            frame_idx += 1
            continue

        if in_frame:
            buf_lines.append(line.strip())


def main() -> None:
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)
    port = sys.argv[1]
    outdir = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("frames")
    receive_frames(port, outdir)


if __name__ == "__main__":
    main()
