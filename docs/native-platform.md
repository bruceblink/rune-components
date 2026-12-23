# G2.2 原生专项复验手册

## 环境与固定来源
从 GitHub 或本地工程检出准确候选提交，确认 compatibility-policy.json。
在各真实桌面设备上使用 Rust 1.99.1；macOS 优先，Apple Silicon 与 Intel 分开记录；Windows x64 MSVC；Linux 分别记录 Wayland/X11。缺任何设备则该行 BLOCKED。
设备上重新编译，不能使用实验环境 Linux 二进制。先运行 Cargo metadata 与基线门禁。
```sh
cargo +1.99.1 build --locked -p rune-components-gallery --features visual,native-perf
python scripts/native_device.py --binary target/debug/rune-components-gallery --out device-window-sift-zh --product sift --locale zh-Hans
python scripts/native_device.py --binary target/debug/rune-components-gallery --out device-10hz --mode perf --rate 10 --runs 3
python scripts/native_device.py --binary target/debug/rune-components-gallery --out device-60hz --mode perf --rate 60 --runs 3
```
Windows 将二进制路径末尾改为 rune-components-gallery.exe，使用 PowerShell 与 Python 3.11+。输出目录须不存在。每个产品和主题、语言都执行独立窗口场景。脚本清除继承的 Rune/Gallery 实验环境变量并校验源提交和锁文件；二进制哈希不是可复现构建证明，必须同时保存本机构建命令、日志、Rust 版本与耗时。脚本退出成功仅表示可以进行人工审查。

## 原生功能与视觉记录
沿用 g22-native-checklist.md。每项记录平台、真实硬件/虚拟机、图形后端、系统输入法及版本、缩放、实际窗口大小、操作、期望、实际、PASS/FAIL/BLOCKED、证据文件 SHA256、复核人。
- macOS: 系统拼音/日语，VoiceOver；Retina 与普通显示器；独立测试 Intel/Apple Silicon（如果设备可用）。
- Windows: Microsoft Pinyin/IME，日语 IME，Narrator；100/150/200%。
- Linux: IBus/Fcitx5 拼音与日语，Orca，Wayland 与 X11（分别记录实际可用后端）。
- 打开原生窗口，检查鼠标、键盘焦点、按钮禁用/busy、防重复触发、TextInput 预编辑选词/提交/取消/重新转换、组合字符/双向文本、剪贴板与只读。
- Progress: unknown/zero/partial/full-but-unverified/verified，系统减少动态效果与辅助技术。
- 视觉：两个产品 × 深浅主题 × 四语言；320/390/900 逻辑像素；检查字形、裁剪、对比、焦点、缩放、窗口调整。CPU 截图只是参考；不能用跨 OS 像素完全一致性作为门槛。将本机原生截图作为首次平台基线，再在同一硬件/系统/字体/缩放下比较并人工审查差异。
- 不使用真实票据/私人剪贴板数据。保留实际截图或录像及 SHA256。

## 真实设备性能
每种频率至少三次，每次 12 秒，前 2 秒预热，记录实际完成更新、跳过 slot、帧数和 p50/p95/p99。脚本保存 native_workload_sample/end 以及 Rune frame-profile JSONL（RUNE_FRAME_LOG=文件路径）。这些帧阶段包括 CPU 侧构建、布局、绘制、提交等；不是显示器端到端延迟，也不自动证明 GPU 时间。外部采集工具：macOS Instruments/Metal System Trace；Windows ETW/WPR/WPA；Linux perf 与可用 GPU 工具。记录 CPU/GPU、RSS、刷新率、窗口遮挡和电源状态；真实输入到显示延迟需要设备测量。不要把模拟 Runtime 或更新 slot 当作呈现帧。物理设备基线未建立前不制定虚假的绝对门槛；首次三次有效测量建立平台参考，再同硬件评估回归。缺少样本、帧日志、实际设备或证据时保持 BLOCKED。

## 退出条件
三个平台窗口、输入法、视觉、辅助技术及实际设备性能有可复核证据；所有失败修复或明确延期审批。禁止用 metadata、CPU 参考图或模拟输入替代原生证据；当前真实设备门禁保持未通过；不阻塞 G3.0 工程初始化。

## GitHub Actions
ci.yml is the automated three-platform compile/headless/CPU visual gate. native-smoke.yml is a manual three-platform window attempt on hosted runners; Linux uses a virtual compositor. A successful run still requires manual review, not physical-device sign-off. Dedicated physical self-hosted runners may be enrolled later; never run untrusted public PRs on such runners. Use the same scripts and upload logs/screenshots as artifacts.
