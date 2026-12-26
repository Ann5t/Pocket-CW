# 构建和验证 Pocket CW

[使用说明](USAGE.md) · [返回首页](../README.md)

## 代码结构

| 目录 | 职责 |
| --- | --- |
| [crates/calc](../crates/calc) | 表达式与光标、十进制计算、12 个应用、设置和状态序列化。可独立运行测试。 |
| [ui](../ui) 和 [src](../src) | Slint 键盘和机身、公式排版、软件渲染、触摸与长按、异步计算和平台入口。 |
| [platforms/android](../platforms/android) | Java Activity 通过 JNI 传递输入、像素、无障碍信息和本地状态。 |
| [platforms/harmony](../platforms/harmony) | ArkTS 页面经 N-API 加载同一 Rust 内核，Canvas 显示 RGBA 帧。 |
| [platforms/offline](../platforms/offline) | 浏览器在 Worker 中运行 Rust 与 Slint 编译的 WebAssembly，脚本负责文件加载、交互和绘制。 |

两个手机工程均不嵌入 WebView。APK 与 HAP 的原生库包含计算内核、Slint UI 和字体。安装时无需额外下载模型、ROM 或运行资源。

## 从源码开始

在 Windows x64 上安装 Rust、Visual Studio C++ 桌面编译工具、PowerShell 7.3 以上和 Python 3.11 以上。以下命令在仓库根目录运行。首次获取依赖需要网络。测试使用 Rust 1.100.1、Slint 1.19.1、Python 3.12 和 Node 24。

```powershell
git clone https://github.com/Ann5t/Pocket-CW.git
Set-Location Pocket-CW
cargo test --workspace --locked -- --nocapture
cargo clippy --workspace --all-features --all-targets --locked -- -D warnings
cargo fmt --all -- --check
cargo run --example panel --locked
```

只测内核可用 `cargo test --locked -p pocket-calc`。最后一条命令将渲染的示例写入 `artifacts/screens`。要增加连续输入、恢复和切换模式的覆盖范围，可运行以下测试。

```powershell
$env:EXTENDED_CALCULATOR_TEST = '1'
cargo test --locked -p pocket-calc --test transitions
Remove-Item Env:EXTENDED_CALCULATOR_TEST
```

[逐键用例](../crates/calc/tests/keys.txt)每行包括按键、观察位置和预期值，空行表示重新开始。新增用例时尽量从「主屏幕」进入，保留后续结果、修改数据和报错恢复步骤。如修改面板文字，请同步核对字体字形。

[兼容性测试](../crates/calc/tests/compatibility.rs)还会读取 [244 个参考读数](../crates/calc/tests/number_cases.txt)。手动复现可使用[跨端按键表](../tests/manual-keys.txt)。每行依次给出连续键序、无障碍读数的末尾、截图名。首行的 `ON` 会清除计算器的工作数据，只在测试环境运行。

## Android

需要 JDK、Android 平台 35、Build Tools 35.0.0 和 Android NDK。测试使用 JDK 25、NDK 30.0.16248370。将 `JAVA_HOME`、`ANDROID_HOME` 和 `ANDROID_NDK_HOME` 指向各自的安装目录。NDK 目录应直接包含 `toolchains`。

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
./tools/android.ps1
python -X utf8 tools/check-packages.py --only apk
```

脚本用 NDK 编译双架构动态库，调用 aapt2、d8、zipalign 和 apksigner，检查签名和清单，生成 `dist/Pocket-CW-0.2.0-preview.3.apk`。最低 API 26，目标 API 35，版本码 20003。

首次构建会在当前 Windows 账号的 `%LOCALAPPDATA%\Pocket-CW\signing` 创建专用预览签名，口令由 DPAPI 保护。请自行妥善保管签名资料。不同签名不能直接覆盖安装。仓库不含私钥。公开预览版证书的 SHA-256 指纹为

```text
be995b88194eaa2dfaeb50c08f2f4fe7773f6f9434260c803e2a7877b2c3f0f4
```

### 从安装包复测

使用专门的 Android 模拟器，保持解锁、竖屏和飞行模式，选择全新安装。以下测试会修改计算器数据、重启应用、旋转屏幕并保存截图。先用 `adb devices` 确认模拟器序号，再替换示例中的序号。

```powershell
$serial = 'emulator-5554'
adb -s $serial install dist/Pocket-CW-0.2.0-preview.3.apk
adb -s $serial shell am start -W -n io.github.ann5t.pocketcw/.CalculatorActivity
python -X utf8 tools/android-smoke.py --serial $serial
```

输出在 `artifacts/phone`。测试从系统无障碍树读取按键位置和结果，切换横竖屏后会恢复原先的旋转设置。请同时查看输出的白款和黑款截图，确认系统时间与电量图标清晰可见。从同签名的上个版本覆盖安装时，先输入未完成的 `234+`，退回桌面，用 `adb -s $serial install -r dist/Pocket-CW-0.2.0-preview.3.apk` 安装同签名包，重开后输入 `56 EXE`，核对 290。

## HarmonyOS

测试使用 DevEco Studio 的 HarmonyOS SDK 26.0.1.130，工程最低兼容 5.0.0（API 12），目标 SDK 为 26.0.1。使用 SDK 自带的 clang、ohpm、hvigor 和 Node。非默认安装目录可给脚本传入 `-Studio`。

```powershell
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
./tools/harmony.ps1
python -X utf8 tools/check-packages.py --only hap
```

脚本分别构建两种架构的 Rust 静态库，链接 C 适配器，准备图标和许可，调用 hvigor 编译 ArkTS。应用版本由 `AppScope/app.json5` 的 `versionName` 指定，与 `Cargo.toml` 同步。`entry/oh-package.json5` 的 `1.0.0` 仅用于本地模块依赖。输出 `dist/Pocket-CW-0.2.0-preview.3-unsigned.hap`，**该文件未签名，不能直接装到手机**。

### 在鸿蒙手机调试

1. 先运行上面的构建命令。用 DevEco Studio 打开准备好资源和原生库的 `platforms/harmony`。要隔离本地签名信息，可先将这个目录复制到仓库外，在副本中操作。
2. 在项目的 Signing Configs 为应用和测试设备配置自己的开发签名。使用自动签名时，开发者服务会接收应用与设备的调试标识。请确认选择的设备。签名配置、证书和描述文件只留在本机。
3. 解锁手机，选中目标设备并运行 entry。需要从命令行复测时，在已签名的工程目录用 `hdc list targets` 确认连接，替换下面的连接标识。仅在手里已有对应开发签名包时运行。

```powershell
$target = '设备连接标识'
$hap = 'entry/build/default/outputs/default/entry-default-signed.hap'
hdc -t $target install -r $hap
hdc -t $target shell aa start -a EntryAbility -b io.github.ann5t.pocketcw
```

覆盖安装要求签名兼容。若启动时系统提示锁屏，先手动解锁再启动。打开「计算」输入 `6 ÷ 2 ×10ⁿ 3 EXE`，核对 3000。完成 `1/2 + 1/3` 后重新启动应用，核对算式和 5/6 都能恢复。

### 两种桌面检查

先完成上述鸿蒙构建。在 x64 Visual Studio Developer PowerShell 中运行以下命令。

```powershell
./tools/bridge-test.ps1
./tools/harmony-preview.ps1
./tools/harmony-preview.ps1 -HighDensity
```

第一项在 Node 内加载同一份 C 适配器，验证传参、状态、像素和逐键结果。后两项要求 DevEco Studio 已安装桌面 Previewer，使用对应版本的本机预览协议和 Windows 原生库。脚本启动本机预览进程，向 ArkTS 页面发送触摸坐标，从回环地址读取预览帧并关闭本次启动的进程。

在脚本打印的 `artifacts/preview-…` 文件夹查看六张截图。依次应为 1、3/2、黑款 3/2、主屏幕、−1+√3、−1−√3。两种分辨率为 780 × 1600 和 1560 × 3200。脚本检测画面变化，具体读数要看截图。预览器的文件和触感接口会使用模拟实现，仍需签名后在设备上验证冷启动、存储、振动、旋转和返回手势。

完整回放用 `./tools/harmony-preview.ps1 -AllModes`。同一次启动先执行[跨端按键表](../tests/manual-keys.txt)，再执行[12 个应用的逐屏预期](../tests/preview.txt)，共 744 次触摸、63 张结果截图。前一组文件名以 `manual-` 开头，后一组按编号保存。`@0` 至 `@11` 表示点主屏幕对应应用，`⇧` 是 SHIFT，`▤₋` 是分数键，`▤` 是目录键。

## 离线浏览器文件

需要与锁文件对应的 wasm-bindgen CLI。已有该版本时可跳过安装，也可用 `--bindgen` 传入可执行文件路径。

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
python -X utf8 tools/offline.py
python -X utf8 tools/check-packages.py --only html
```

输出 `dist/Pocket-CW-0.2.0-preview.3.html`。自动化检查可选，用 Node 24、playwright-core 和本机 Microsoft Edge 运行。可通过 `BROWSER_PATH` 指定另一份 Chromium 可执行文件。

```powershell
npm install --no-save --no-package-lock playwright-core@1.66.1
node tools/offline-smoke.mjs dist/Pocket-CW-0.2.0-preview.3.html
```

## 打包检查与第三方资源

三端全部构建后运行 `python -X utf8 tools/check-packages.py`。它检查包内身份、架构、16 KiB ELF 段对齐、绑定符号、清单、许可和本机路径，输出文件 SHA-256。APK 签名由 Android 脚本另行校验。

- [第三方许可](../assets/NOTICE.txt)涵盖分发的 Rust 依赖、Slint 和字体。改动依赖后运行 `python -X utf8 tools/notices.py`，再重新打包。
- 界面使用改名的 Noto Sans SC 和 Noto Sans Math 子集，字库已包含在源码中。重新生成时使用 [font.py](../tools/font.py) 文件头指定的字库和 fontTools。
- 常数数据来源见[目录定义](../crates/calc/src/catalog.rs)。数值积分的 Gauss–Kronrod 节点和权重可参照 [QUADPACK DQK15](https://www.netlib.org/quadpack/dqk15.f)。
