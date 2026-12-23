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
| macOS ARM64 | 系统拼音和日语输入法、VoiceOver | Retina 与普通显示器，记录系统缩放 |
| Windows x64 | Microsoft Pinyin/IME、日语 IME、Narrator | 100%、150%、200% |
| Linux | IBus/Fcitx5 拼音和日语输入法、Orca | Wayland 与 X11 分别记录实际可用后端 |

每个平台按以下项目检查。

1. 打开真实原生窗口，检查启动、关闭和窗口调整。
2. 检查鼠标操作、键盘焦点、Button 禁用/busy 状态和防重复触发。
3. 对 TextInput 检查 IME 预编辑、选词、提交、取消、重新转换、组合字符、双向文本、剪贴板和只读行为。
4. 对 Progress 检查 `Unknown`、`Measured` 零值/部分/full-but-unverified 和 `Verified`，再检查系统减少动态效果及辅助技术播报。
5. 对 Notice 检查 `Static`、`Polite` 和 `Assertive` 角色与实际播报，确认语气不会替代消息内容。
6. 检查两个产品参考场景、浅深主题、四种语言和 320/390/900 逻辑像素布局，记录字形、裁剪、对比、焦点、缩放和窗口调整结果。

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

G4.1 组件工程验收已通过 PR #4 的三平台托管 CI。Rune Components Gallery 已完成一次 macOS 原生标题栏回归。其他窗口场景、真实 IME、屏幕阅读器、GPU 和真实设备性能仍未验收。Siftivra 的主题切换布局另有独立的 macOS 应用窗口验收记录，该记录适用于 Siftivra 产品。[Siftivra 界面验收记录](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/docs/ui/53-sidebar-theme-and-reader-layout.md)

使用 macOS 27.2.1 ARM64，在 SHA-256 为 `1e9f3cf30c80edb1adf0b2216e427476536ccaec5eef6206c6b0519aff3334b8` 的 Gallery 二进制中检查 `Siftivra / Secondary` 场景。原生红黄绿标题栏按钮在普通、放大和还原状态下均未遮挡内容标题。触发刷新后，搜索框获得焦点。窗口放大和还原后，已输入的文字仍保留。Rune 未启用 Apple GPU backend，因此本次窗口使用 CPU renderer。此记录只覆盖一个 Gallery 原生窗口场景，不能作为 GPU、IME、VoiceOver 或 G5 完整验收结果。
