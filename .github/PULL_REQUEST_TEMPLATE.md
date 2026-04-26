<!-- 简述本 PR 做了什么。如果是新增传感器 driver，请按下方清单逐项确认。 -->

## 类型

- [ ] 新增传感器 driver
- [ ] 主 crate 改进（LCD_CAM / DMA / XCLK）
- [ ] traits 修改（**注意：会触发所有 driver 重新适配**）
- [ ] Bug 修复
- [ ] 文档 / CI / 工具

## 新增传感器 driver 检查清单

（参考 [docs/ADDING_NEW_SENSOR.md](../docs/ADDING_NEW_SENSOR.md)）

- [ ] M1 probe 在硬件上返回 `Ok(true)` —— 附串口截图
- [ ] M3 init 后 VSYNC 周期性下降 —— 附逻辑分析仪截图
- [ ] M5 抓到的图像视觉上正确 —— 附 PNG（≤ 50KB）
- [ ] 寄存器表保留 Apache-2.0 / MIT 版权声明
- [ ] `cargo clippy --no-deps` 无 warning
- [ ] 在 `esp32-cam-detect` 添加 feature flag + 检测分支
- [ ] 添加 `examples/sensor_<name>_demo.rs`
- [ ] README 支持矩阵更新一行
- [ ] CHANGELOG 添加条目

## 测试硬件

- 板型：（如 ESP32-S3-DevKitC-1-N16R8）
- 摄像头模块：（如 AI-Thinker OV2640 模块）
- 验证分辨率 / 格式：（如 QVGA + JPEG）
