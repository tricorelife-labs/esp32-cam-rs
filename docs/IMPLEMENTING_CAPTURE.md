# 实现 `Camera::capture()` 指南（M4-M5 阶段）

本文档描述 `esp32-cam` crate 中 `Camera<S>::capture()` 方法的完整实现路线，
基于 `esp-hal 1.0` 的 LCD_CAM 模块 API。

> ⚠️ 该实现需要 ESP32-S3 实物 + OV2640 接线 + 逻辑分析仪验证。
> 在硬件验证前不要 merge。

---

## 1. esp-hal LCD_CAM API 索引

参考：`esp-hal/src/lcd_cam/cam.rs`

### 关键类型

| 类型 | 作用 |
|------|------|
| `LcdCam<'d, Blocking>` | LCD_CAM 外设容器（含 LCD + Camera）|
| `Cam<'d>` | LCD_CAM 中分到的 Camera 子模块的"凭证" |
| `cam::Camera<'d>` | 真正的摄像头实例（对应我们的内部状态）|
| `cam::Config` | 时钟频率 / 字节序 / VSYNC 滤波等配置 |
| `cam::CameraTransfer<'d, BUF>` | 进行中的 DMA 传输 |
| `DmaRxBuf` | DMA 接收缓冲（来自 `esp_hal::dma`）|

### 构造流程

```rust
use esp_hal::{
    lcd_cam::{LcdCam, cam::{self, Camera as EspCamera, Config as CamConfig}},
    dma::{DmaChannel0, DmaRxBuf, DmaDescriptor},
    time::Rate,
};

let lcd_cam = LcdCam::new(peripherals.LCD_CAM);
let cam_handle = lcd_cam.cam;

let config = CamConfig::default().with_frequency(Rate::from_mhz(20));

// DMA 描述符 — 注意必须放 SRAM
static mut RX_DESCRIPTORS: [DmaDescriptor; 8] = [DmaDescriptor::EMPTY; 8];

let dma_channel = peripherals.DMA_CH0;

let camera = EspCamera::new(cam_handle, dma_channel, config)?
    .with_master_clock(peripherals.GPIO15)  // XCLK out
    .with_pixel_clock(peripherals.GPIO13)   // PCLK in
    .with_vsync(peripherals.GPIO6)
    .with_h_enable(peripherals.GPIO7)       // HREF
    .with_data0(peripherals.GPIO11)
    .with_data1(peripherals.GPIO9)
    .with_data2(peripherals.GPIO8)
    .with_data3(peripherals.GPIO10)
    .with_data4(peripherals.GPIO12)
    .with_data5(peripherals.GPIO18)
    .with_data6(peripherals.GPIO17)
    .with_data7(peripherals.GPIO16);
```

### 抓帧流程

```rust
// QVGA RGB565 = 320 * 240 * 2 = 153,600 字节，需要放 PSRAM
let frame_buf: &'static mut [u8] = /* PSRAM 分配 */;

let dma_rx_buf = DmaRxBuf::new(unsafe { &mut RX_DESCRIPTORS }, frame_buf)?;

// 启动 DMA。receive 消耗 camera，返回 in-flight transfer
let transfer = camera.receive(dma_rx_buf).map_err(|(e, _, _)| e)?;

// 阻塞等待。返回 (Result, camera, dma_buf)
let (result, camera_back, dma_buf_back) = transfer.wait();
result?;

// dma_buf_back 持有完成的帧
let frame: &[u8] = dma_buf_back.received_data();
```

---

## 2. `Camera<S>` 结构设计

```rust
// crates/esp32-cam/src/camera.rs

use core::cell::RefCell;
use esp_hal::dma::{DmaDescriptor, DmaRxBuf};
use esp_hal::lcd_cam::cam::Camera as EspCamera;

const RX_DESC_COUNT: usize = 16;

pub struct Camera<S: CameraSensor> {
    sensor: S,
    config: CameraConfig,
    width: u16,
    height: u16,
    // esp-hal Camera 持有 + DmaRxBuf 持有
    // Option 因为 receive 临时消耗 camera，wait 后还回来
    inner: Option<EspCamera<'static>>,
    dma_buf: Option<DmaRxBuf>,
    rx_descriptors: &'static mut [DmaDescriptor],
    frame_buf: &'static mut [u8],
}

impl<S: CameraSensor> Camera<S> {
    /// 用户负责构造好 EspCamera 和 PSRAM frame_buf 后传入
    pub fn new(
        sensor: S,
        cam: EspCamera<'static>,
        rx_descriptors: &'static mut [DmaDescriptor],
        frame_buf: &'static mut [u8],
    ) -> Self {
        Self {
            sensor,
            config: CameraConfig::default(),
            width: 0,
            height: 0,
            inner: Some(cam),
            dma_buf: None,
            rx_descriptors,
            frame_buf,
        }
    }

    pub fn capture(&mut self) -> Result<&[u8], Error<S::Error>> {
        let cam = self.inner.take().ok_or(Error::LcdCam("camera in flight"))?;

        // 重新构造 DmaRxBuf（每次抓帧重置）
        let buf = DmaRxBuf::new(self.rx_descriptors, self.frame_buf)
            .map_err(|_| Error::Dma("rx buf init"))?;

        let transfer = cam.receive(buf).map_err(|(e, c, _)| {
            self.inner = Some(c); // 失败时归还 camera
            Error::Dma("receive start")
        })?;

        let (result, cam_back, buf_back) = transfer.wait();
        self.inner = Some(cam_back);

        result.map_err(|_| Error::Dma("wait"))?;

        // 从 buf_back 取出实际数据。注意 received_data 长度 == DMA 实际写入字节数
        let frame_size = (self.width as usize)
            * (self.height as usize)
            * (self.sensor.current_bytes_per_pixel() as usize);

        Ok(&self.frame_buf[..frame_size])
    }
}
```

---

## 3. PSRAM 帧缓冲分配

```rust
// crates/esp32-cam/src/psram_alloc.rs

use esp_alloc::HeapRegion;

extern crate alloc;
use alloc::vec::Vec;

/// 在 PSRAM 中分配指定大小的帧缓冲（cache-line 对齐）。
pub fn alloc_frame_buffer(size: usize) -> Result<&'static mut [u8], AllocError> {
    // ESP32-S3 cache line 是 32 字节，DMA 要求对齐
    let aligned = (size + 31) & !31;

    // 用 esp-alloc 的 PSRAM 分配器（用户必须先调用 psram_allocator! 宏初始化）
    let mut buf = Vec::with_capacity_in(aligned, esp_alloc::PSRAM_ALLOCATOR);
    if buf.capacity() < aligned {
        return Err(AllocError::OutOfMemory);
    }
    // SAFETY: 我们刚保证了 capacity ≥ aligned
    unsafe { buf.set_len(aligned); }

    // 让出所有权 - 永久持有（leak）。摄像头帧缓冲生命周期与程序相同。
    let leaked: &'static mut [u8] = Box::leak(buf.into_boxed_slice());
    Ok(leaked)
}
```

用户在 main 中需要：

```rust
esp_alloc::psram_allocator!(peripherals.PSRAM, esp_hal::psram);
```

---

## 4. XCLK 时钟生成

```rust
// crates/esp32-cam/src/xclk.rs

use esp_hal::{
    ledc::{
        Ledc, LowSpeed,
        channel::{self, ChannelIFace},
        timer::{self, TimerIFace},
    },
    peripherals::GPIO15,
    time::Rate,
};

pub fn start_xclk(
    ledc: &Ledc<'static, LowSpeed>,
    gpio: GPIO15<'static>,
    frequency: Rate,
) -> Result<(), &'static str> {
    let mut timer = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    timer
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty1Bit,
            clock_source: timer::LSClockSource::APBClk,
            frequency,
        })
        .map_err(|_| "timer config")?;

    let mut channel = ledc.channel::<LowSpeed, _>(channel::Number::Channel0, gpio);
    channel
        .configure(channel::config::Config {
            timer: &timer,
            duty_pct: 50,
            pin_config: channel::config::PinConfig::PushPull,
        })
        .map_err(|_| "channel config")?;

    Ok(())
}
```

注意：XCLK 一旦启动就常驻，让出 timer 和 channel（Drop 会停掉时钟）。
建议把 `Ledc<'static>` 也用 `static_cell::StaticCell` 静态化。

---

## 5. 验证步骤（M4-M5）

### M4: 单行采集（最小验证）

1. 用一个 SRAM buffer（不用 PSRAM，避免一上来就被多变量纠缠）
2. 配置 LCD_CAM 但只触发一行 HREF 的 DMA
3. 检查 buffer 中数据非全 0、非全 0xFF

```rust
let mut buf = [0u8; 640]; // 320 * 2
// configure LCD_CAM with line interrupt
let transfer = camera.receive(/* 640 bytes */)?;
let (_, camera, buf) = transfer.wait();

let max = buf.iter().max().unwrap();
let min = buf.iter().min().unwrap();
assert!(*max > *min, "data should vary");
```

### M5: 整帧采集

1. 切到 PSRAM 帧缓冲（150KB QVGA）
2. 抓一整帧
3. 通过 UART 把 base64 数据传到 PC
4. PC 端 `tools/dump_to_png.py` 还原

成功标准：拍人脸能看出轮廓。

---

## 6. 已知陷阱

| 问题 | 解决 |
|------|------|
| DMA 描述符放在 PSRAM → DMA 读不到 | 描述符必须放 SRAM（`#[link_section = ".dram1"]` 或默认 BSS） |
| PSRAM 帧缓冲未对齐 → cache 不一致 | `(size + 31) & !31` 对齐到 32 字节 |
| XCLK 频率配错（如 12MHz）| OV2640 寄存器表是按 24MHz 调的，必须严格 24MHz |
| VSYNC/HREF 极性反 | `Config::default().with_invert_vsync(true)` |
| receive 阻塞但帧来不及 | DMA timeout = 0 (永久等待) 或加 line_interrupt |

---

## 7. 完整 example：`m5_qvga_to_uart.rs`

参考 `examples/m5_qvga_to_uart.rs` 文件头注释。把上述各段代码组合起来即可。
