# 随身科学计算器

Pocket CW 参考 fx-999CN CW 的按键布局，让你在手机上用熟悉的键序输入分数、根号和方程。12 个中文应用都能离线使用，无需账号。

**[下载预览版](https://github.com/Ann5t/Pocket-CW/releases)** · [按键示例](docs/USAGE.md) · [源码构建](docs/BUILD.md) · [更新记录](CHANGELOG.md)

- **Android**　在发布页的 **Assets** 下选择 `.apk`。支持 Android 8.0 及以上的 ARM64 和 x86_64 设备。
- **HarmonyOS**　提供原生工程。HAP 还缺设备签名和上机验证，暂时没有可直接安装的鸿蒙包。
- **离线试用**　下载 `.html`，用支持 WebAssembly 的新版浏览器打开。聊天软件和文件管理器的预览窗口可能无法运行。已在桌面 Edge 和 Chromium 断网测试。

<p align="center">
  <img src="docs/images/light.png" width="39%" alt="白款面板，在度数模式计算 sin(30) + √9 + 2，结果为 11/2">
  <img src="docs/images/exact-root.png" width="39%" alt="黑款面板，方程 x² + 2x − 2 = 0 的第一根为 −1 + √3">
</p>

## 先算一道分数题

打开「计算」，依次按 `1` `分数` `2` `→` `+` `1` `分数` `3` `EXE`，应得到 **5/6**。分数键在根号左侧。按右键离开分母，后面的加号就会落在分数外。

按「主屏幕」切换到统计、分布、表格、方程、矩阵等应用。点右上角切换黑白机身，当前算式会保留。日常清屏用 `AC`，**按 `ON` 会清空算式、历史、变量和已定义的函数**。

## 版本范围

当前源码版本为 `0.2.0-preview.2`。Android 第一版用户可直接覆盖安装，保留计算记录。上图来自 Android 15 模拟器。两端共用 Rust 计算内核和 Slint 界面，浏览器文件由同一份代码编译生成。可查看[验证范围和已知限制](docs/USAGE.md#验证范围和已知限制)。

本项目为独立实现，与卡西欧无隶属关系。未使用原机固件。尚未完成实体机逐键、逐屏与精度比对，重要结果请交叉核对。

<a href="https://slint.dev"><img src="assets/MadeWithSlint-logo-whitebg.png" alt="Made with Slint" width="155"></a>

[第三方许可与署名](assets/NOTICE.txt)
