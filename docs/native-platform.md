# 原生平台复核手册

## 固定来源与启动

从 GitHub 或本地检出指定的组件提交，先核对 `compatibility-policy.json`、Rust 版本和锁定依赖。每台设备使用 Rust `1.99.1` 重新构建 Gallery，不复用其他系统生成的二进制。

支持的原生记录范围如下。

- macOS 只记录 ARM64 设备。
- Windows x64 使用 MSVC 工具链。
- Linux 分别记录实际运行的 Wayland 或 X11 后端。

先运行 `cargo metadata --locked` 和 [验收标准](acceptance-standard.md) 中的本地检查，再构建并启动 Gallery。

```sh
cargo +1.99.1 build --locked -p rune-components-gallery --features visual,native-perf
mkdir -p evidence/native
python scripts/native_device.py --binary target/debug/rune-components-gallery --out evidence/native/window-sift-zh --product sift --locale zh-Hans
python scripts/native_device.py --binary target/debug/rune-components-gallery --out evidence/native/perf-10hz --mode perf --rate 10 --runs 3
python scripts/native_device.py --binary target/debug/rune-components-gallery --out evidence/native/perf-60hz --mode perf --rate 60 --runs 3
```

macOS ARM64 的正式设备测量需显式启用 Rune Metal 后端，并记录编译器版本与 Gallery 哈希。

```sh
cargo +1.99.1 build --locked -p rune-components-gallery --features visual,native-perf,rune/metal-backend
shasum -a 256 target/debug/rune-components-gallery
python scripts/native_device.py --binary target/debug/rune-components-gallery --out evidence/native/perf-metal-10hz --mode perf --rate 10 --runs 3
python scripts/native_device.py --binary target/debug/rune-components-gallery --out evidence/native/perf-metal-60hz --mode perf --rate 60 --runs 3
```

Windows 使用 `target/debug/rune-components-gallery.exe`，并在 PowerShell 与 Python 3.11+ 环境运行。每个输出目录必须预先不存在。每个产品、主题和语言组合使用独立窗口场景。

脚本会清除继承的 Rune/Gallery 实验环境变量，并核对源码提交和锁文件。性能采集会为受控的 Gallery 子进程设置 `RUNE_GPU_LOG=1`，并把 Rune 后端诊断写入每次采集的 `run-*.log`。在 macOS ARM64 测量中，应在每个日志中确认 Rune 报告使用 Metal 后端。若日志报告 GPU 初始化失败并改用 CPU renderer，应保留该结果，不能将 CPU 数据记作 Metal 性能。脚本不会依据诊断文字改变 receipt 状态。二进制哈希不能证明可复现构建。记录构建命令、日志、Rust 版本、耗时和二进制 SHA256。脚本成功只表示检查程序执行完毕，仍需人工复核。

## 原生检查清单

每条记录包含平台、设备或虚拟机型号、处理器架构、图形后端、输入法名称与版本、系统缩放、窗口尺寸、操作步骤、期望结果、实际结果、状态、证据 SHA256 和复核人。不可用项写 `BLOCKED`，未执行项写 `NOT_RUN`。

| 平台 | 输入法与辅助技术 | 显示配置 |
| --- | --- | --- |
| macOS ARM64 | ABC、Apple SCIM 简体拼音（ITABC）、VoiceOver | Retina 与普通显示器，记录系统缩放 |
| Windows x64 | 英文键盘、Microsoft Pinyin、Narrator | 100%、150%、200% |
| Linux | 英文键盘、实际可用的 IBus/Fcitx5 简体中文拼音、Orca | Wayland 与 X11 分别记录实际可用后端 |

当前原生文字输入验收要求覆盖英文输入和简体中文输入。日语界面、日语控件标签和日语无头场景继续参与兼容检查。实际日语 IME 不属于当前必需设备条件。

每个平台按以下项目检查。

1. 打开真实原生窗口，检查启动、关闭和窗口调整。
2. 检查鼠标操作、键盘焦点、Button 禁用/busy 状态和防重复触发。
3. 对 TextInput 检查 IME 预编辑、选词、提交、取消、重新转换、组合字符、双向文本、剪贴板和只读行为。
4. 对 Progress 检查 `Unknown`、`Measured` 零值/部分/full-but-unverified 和 `Verified`，再检查系统减少动态效果及辅助技术播报。
5. 对 Notice 检查 `Static`、`Polite` 和 `Assertive` 角色与实际播报，确认语气不会替代消息内容。
6. 检查两个产品参考场景、浅深主题、英文和简体中文输入、以及 320/390/900 逻辑像素布局。记录字形、裁剪、对比、焦点、缩放和窗口调整结果。四种界面语言仍由本地化视觉场景检查。

CPU 截图用于参考布局和文本回归。不要要求不同操作系统的像素完全一致。首次原生截图建立该平台基线，之后只在同一硬件、系统、字体和缩放配置下比较并人工检查差异。

不得使用真实传输票据或私人剪贴板内容。保留实际截图或录像及 SHA256。

`scripts/native_device.py` 会清除继承的 `GALLERY_*` 和 `RUNE_*` 环境变量，并固定运行组件演示场景。要单独检查 Notice，请直接启动 Gallery，并显式设置 `GALLERY_STORY=notice`。

macOS/Linux shell 示例：

```sh
GALLERY_STORY=notice GALLERY_PRODUCT=sift GALLERY_THEME=dark GALLERY_LOCALE=zh-Hans target/debug/rune-components-gallery --native
```

Windows PowerShell 示例：

```powershell
$env:GALLERY_STORY = "notice"
$env:GALLERY_PRODUCT = "sift"
$env:GALLERY_THEME = "dark"
$env:GALLERY_LOCALE = "zh-Hans"
.\target\debug\rune-components-gallery.exe --native
```

关闭窗口后清除这些环境变量，避免后续原生场景继承 Notice 配置。

## 真实设备性能

每种频率至少运行三次，每次 12 秒并预热 2 秒。记录完成更新数、跳过 slot、帧数和 p50/p95/p99。脚本输出 `native_workload_sample`、`native_workload_end` 和 Rune `frame-profile` JSONL，使用 `RUNE_FRAME_LOG` 指定日志路径。

Rune 阶段记录 CPU 侧构建、布局、绘制和提交等信息。它不表示显示器端到端延迟，也不能单独证明 GPU 时间。外部采集工具可用 macOS Instruments/Metal System Trace、Windows ETW/WPR/WPA、Linux `perf` 和可用的 GPU 工具。记录 CPU、GPU、RSS、刷新率、窗口遮挡和电源状态。真实输入到显示延迟需要设备测量。

不要将模拟 Runtime 或更新 slot 当作显示帧。物理设备基线建立前不设绝对性能阈值。先记录三次有效测量，再在同硬件上检查回归。缺少设备、帧日志或性能样本时保持 `BLOCKED`。

## 托管 CI 与原生证据

`.github/workflows/ci.yml` 负责三平台编译、无头测试和 CPU 视觉检查。`.github/workflows/native-smoke.yml` 在托管 runner 上手动尝试窗口启动。Linux 使用虚拟 compositor。托管窗口启动成功仍需人工审查，也不能作为物理设备验收。

专用物理设备 runner 可在获准后接入。不得让不受信任的公开 PR 在此类 runner 上执行。上传日志和截图作为工作流证据，明确写出设备或虚拟机环境。

## 当前状态

G4.1 组件工程验收已通过 PR #4 的三平台托管 CI。Rune Components Gallery 已完成一次 macOS 原生标题栏回归，并在一台 Apple M5 Pro 上采集了 10 Hz 与 60 Hz 两组 Rune Metal 后端下的 CPU 侧帧时间。该采集提供单机帧基线，不代表 GPU 用时、屏幕刷新性能或完整设备验收。真实 IME、屏幕阅读器、GPU 用时、输入到显示延迟、Windows 和 Linux 仍未验收。Siftivra 的主题切换布局另有独立的 macOS 应用窗口验收记录，该记录适用于 Siftivra 产品。[Siftivra 界面验收记录](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/docs/ui/53-sidebar-theme-and-reader-layout.md)

使用 macOS 27.2.1 ARM64，在 SHA-256 为 `1e9f3cf30c80edb1adf0b2216e427476536ccaec5eef6206c6b0519aff3334b8` 的 Gallery 二进制中检查 `Siftivra / Secondary` 场景。原生红黄绿标题栏按钮在普通、放大和还原状态下均未遮挡内容标题。触发刷新后，搜索框获得焦点。窗口放大和还原后，已输入的文字仍保留。Rune 未启用 Apple GPU backend，因此本次窗口使用 CPU renderer。此记录只覆盖一个 Gallery 原生窗口场景，不能作为 GPU、IME、VoiceOver 或 G5 完整验收结果。

### macOS NSAccessibility 树检查

另一个 Gallery 二进制包含 macOS Accessibility 支持，使用以下独立命令构建。该构建不更改默认 feature。

```sh
cargo +1.99.1 build --locked -p rune-components-gallery --features visual,native-perf,rune/metal-backend,rune/accessibility
shasum -a 256 target/debug/rune-components-gallery
```

检查二进制 SHA-256 为 `1d8aac421f6d690edf05a2d8cb79100962bbc0bc55c00d648f3f37febb30923f`。包括只读场景在内，五次窗口启动日志均确认 Rune Metal 后端。Siftivra 简体中文浅色场景的原生 AX 树包含刷新 button、搜索 text field 和等待进度 progress indicator。通过 AX 操作刷新后，button 状态显示 disabled。点击搜索框使其获焦，再通过键盘输入 `AX test`，原生 AX 树随后报告相同的 Value。

RoamSend 简体中文深色场景中，`GALLERY_PROGRESS=full` 的 AX Value 为“等待验证”，`GALLERY_PROGRESS=verified` 的 AX Value 为“已验证”。日文深色 Notice 场景显示五个可访问名称和描述，五种语气文字均可见。

ReadOnly 验证在 RoamSend 简体中文深色场景设置 `GALLERY_INPUT=readonly`。点击 text field 使其获焦，再分别尝试辅助技术 `setValue` 和键盘输入。两种操作后 AX Value 都没有变化，截图仍显示占位符。Rune AX 树仍把字段标为 `settable`，所以此结果只说明两种输入在这次运行中未写入文字，不能证明 AX 角色或操作状态表达完整。此检查没有验证 VoiceOver 播报或 IME 组合输入。

Gallery 二进制 `620f2545654aa1a2e27ce6bde84f3f994bf0735923cc1fa0ac8362dfa0648ac1` 的 macOS 原生 CUA 复核使用 Apple SCIM 简体拼音（ITABC）。`nihao` 预编辑时 AX value 保持原值。Escape 取消组合，Space 提交“你好”。检查还覆盖非空预编辑取消和混合文字粘贴。ReadOnly 下 AX 设置、键盘输入和粘贴没有改变 value。Disabled 字段在点击与 Tab 后都没有获得焦点。CUA 仍报告 ReadOnly 和 Disabled 的 AX value 为可设置，但设置尝试没有修改内容。以下日志 SHA-256 分别对应三次窗口运行。

| 状态 | 原生窗口日志 SHA-256 |
| --- | --- |
| Editable | `ff38218936b1fc0e13b733bd8946a43195dce500cf99c908857ee255b73a9361` |
| ReadOnly | `68b95b2bcdeacce827ff4b335228c21d0ae07e401513924b059957bde4cb4` |
| Disabled | `e27e7ba990e143dd98202825aef6aedc2b9aa9af8a5f07380f1f2cc5fae959e0` |

这项证据绑定在 Gallery `620f254`。它没有证明较新预填样本的实窗结果，也没有解决 AX setter 可用性显示问题。

### 预填文本 TextInput 复核（2026-12-24）

Gallery 增加只用于手工复核的 `GALLERY_INPUT_SAMPLE=1`。它在组件场景填入 `synthetic sample (not a ticket)`。默认状态和本地化参考矩阵保持不变。

Rust/Cargo `1.99.1` 构建的 Metal 与 Accessibility Gallery 二进制 SHA-256 为 `347f1658813a0a8814f6eec3a37a7bbe4cd0a8c49adc30e9854483aaebbea71a`。带 `RUNE_GPU_LOG=1` 的原生入口限定运行约 6 秒，日志确认使用 Metal 后端。日志 SHA-256 为 `ccd424a9c2dd4674b2f9e006a78c34a9b5a3921880a3bd5cccb2f0a629a83f68`。该次未在窗口内进行输入。

本地无头 ReadOnly 场景显示预填文本和 read-only 状态，并且无 `set-value` 操作。PNG SHA-256 为 `8adc1cd506f34b846d9a26ad966e4b5cb6a85516f345d7342d6003d3527f4cac`，辅助树 SHA-256 为 `dc1fab5ab10ea8f633efc00875ac8a2a2cc56728b3d9f6aa6bb5ae579e14d6c0`。CUA 多次无法发现或启动这一新构建的交互窗口，因此该提交的真实窗口输入、剪贴板和 AX setter 结果保持 `NOT_RUN`。此前 `620f254` Gallery 二进制的真实 SCIM 拼音复核仍是独立证据，不替代新构建验收。

原有本地化视觉矩阵清除 `GALLERY_INPUT_SAMPLE` 后运行。它与 `49ed234` 默认基线的 `80/80` PNG 和 `80/80` 辅助树保持一致。

RoamSend R0 的另一个独立原生 CUA 复核绑定 RoamSend `main` `667fbe84301e1239c4bc29153f7a94f00e95d52f` 和二进制 SHA-256 `d3565edb7fe6f7a31c3d5c4729abafc8193e8290488ef2d8bf5bcacbeb4aeded`。它检查了 ABC 英文输入、Apple SCIM 简体拼音输入、只读和禁用行为、原有 switch，以及状态 Notice。窗口日志 SHA-256 为 `d160c2a35f45eca883cf92c8c2b4755812fcecd266101b303b8826afc30f76e5`。[RoamSend R0 验收记录](https://github.com/bruceblink/roamsend/blob/667fbe84301e1239c4bc29153f7a94f00e95d52f/experiments/rune-r0/README.md)

### Apple M5 Pro 单机帧时间基线

该次采集固定于 Rune Components `dc41f5b6b400927959be0ad8d3ba3c7523a5b1b8`、Rune `080b6271e3f0d3e15b2d7c0a718265217a6a8084`、Rust `1.99.1` 与 `Cargo.lock` SHA-256 `f66ccb3354a4e9d696d3b970290ae50c3c0d173ddb27d73ed939964ff577719f`。Gallery 构建命令为 `cargo +1.99.1 build --locked -p rune-components-gallery --features visual,native-perf,rune/metal-backend`。二进制 SHA-256 为 `a129a2199f265b2ca7550574a3c564960713a50be75de152720b59a74f1ce5c0`。七次运行的后台日志都报告 `Rune's Metal backend on Apple M5 Pro`。10 Hz receipt SHA-256 为 `b123105d9a6ee60bbc3475b116b35d1c9c613744dc462ca7725f1ee1ed1327ab`。三次 60 Hz 初始测量的 receipt SHA-256 为 `b28406932e19e2fde71ba6f81280d519d56b5d39ce3145d510728ba6c523e16e`。10 Hz 与初始 60 Hz 的逐次帧数、阶段数据、帧文件和运行日志汇总 SHA-256 为 `725afe658ea75551534aa51f02c5b7a6343d4c345e803164b0ab4ba97bd22fd0`。

测试设备为 Mac `Mac17,8`、Apple M5 Pro、64 GB 内存、macOS `27.2.1`。设备接入 AC 电源。主显示器为 1728×1117 逻辑像素、2× 缩放，系统报告 120 Hz 模式。采集使用 `Siftivra / Secondary`、浅色、简体中文场景。每次运行时 `RUNE_GPU_LOG=1` 确认 Metal 后端。CUA 检查确认标准标题栏、刷新操作、搜索输入和控件布局正常。系统报告的 120 Hz 是显示模式信息，未作为本次刷新频率或端到端性能测量结果。

表中“更新次数”来自覆盖完整约 12 秒的 `native_workload_end`，跳过槽是 elapsed 达到 2 秒后的 `native_workload_sample` 所报告跳过槽数之和。`frames` 列分别表示全程帧记录数，以及排除首条 Rune draw 时间后前 2 秒帧记录后的数量。`total` 的 p50/p95/p99 也只按该热身过滤后的帧计算。它是从 draw 入口到 `present` 调用结束的主线程墙钟耗时，不是 GPU 执行时间或显示刷新周期。进程 CPU 和内存数据来自约每 2 秒一次的 `ps` 抽样。

| 频率 | 轮次 | 更新次数 | 跳过更新槽 | 帧记录数 全段/热身后 | 帧总耗时 p50/p95/p99 ms | 抽样峰值 CPU % | 抽样峰值 RSS KiB | `run-*.log` SHA-256 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 10 Hz | 1 | 119 | 0 | 121/100 | 2.6225/2.8270/2.8590 | 16.8 | 208144 | `1ee6919a34dbfd0de7eeeb4f1fb60124338f9e83e763d6ab0bf6d4ea9ea82ae8` |
| 10 Hz | 2 | 119 | 0 | 121/100 | 2.1270/2.2508/2.2740 | 13.5 | 208688 | `effa98945c3f88fc3bd7c1c3b46c457142fa7ab038157ea65808151bc5856b9b` |
| 10 Hz | 3 | 119 | 0 | 123/100 | 2.1728/2.4918/2.9498 | 9.9 | 208496 | `18506744195dfd72031a82544b6ca484d3fce21207d2e4921baf2a0a5e60c775` |
| 60 Hz | 1 | 714 | 0 | 715/600 | 2.2490/3.7453/5.3281 | 26.1 | 207920 | `df0ed83317867dd99f9bf57088c5204d2ffe40965d419662b06151a72e6cd7ee` |
| 60 Hz | 2 | 715 | 0 | 716/600 | 2.5405/2.7546/2.8461 | 24.8 | 207968 | `e0b8e36b6278c33c1d31e11fe36d980a4fd1aaae6d2638bc39183b1d4dd709b3` |
| 60 Hz | 3 | 698 | 12 | 404/374 | 2.2471/2.5632/2.7990 | 20.6 | 209408 | `fd9a06782f2f5103528e852c05022d3953b43a5b2965f29019192324cbd0568e` |

10 Hz 和初始 60 Hz 数据分别写入一个包含三轮的 receipt，共两个 receipt JSON。60 Hz 第 3 轮有一个 `5205.1326 ms` 最大帧记录间隔，且记录到 404 帧，其他两轮分别记录 715 与 716 帧。该次没有采集窗口遮挡或焦点状态，间隔原因未确定。该轮的 p50/p95/p99 只对实际记录到的帧计算。p95 不能覆盖或消除该长间隔。

随后另做一轮独立的 60 Hz 重测。该轮记录 716 帧，热身后 600 帧，完成 715 次模型更新，跳过 0 个更新槽。帧总耗时 p50/p95/p99 为 `1.8412/2.1778/2.4090 ms`，最大相邻帧记录间隔为 `55.5385 ms`。重测没有复现超过 5 秒的间隔。它不替换初始第 3 轮，也没有确定其原因。该单轮保存为第三个 receipt JSON。SHA-256 为 `d238a08481aad9e3c23e931933eb7ca2d95971466704b6d15de8596dce1c71a2`。运行日志 SHA-256 为 `9b9bb0bbe4b53d8af32c455f0d7f7fb932cc66cd3086e3e8a03a80c4b37f7322`。

三个 receipt JSON 共涵盖七次运行，receipt 状态均为 `MANUAL_REVIEW_REQUIRED`。单机数据为 Rune 主机侧帧耗时初始基线，不能解释为 GPU 耗时或 120 Hz 显示指标。未采集 GPU 计时、输入到显示延迟、VoiceOver 或系统 IME 结果。Windows、Linux 和 G5 项目仍未完成。
