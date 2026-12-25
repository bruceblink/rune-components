# Rune Components 设计与开发计划

更新日期：2026-12-24

**当前进度** G4.2 消费者源码和 Rune Kit Core API 对照已完成。固定上游 `IconButton` 通过合成 Runtime 表达 Siftivra action 和 RoamSend pressed toggle 行为，未发现需要新增的公共 API。当前 Siftivra `3a6e84c` 本地探针通过 `32/32`，RoamSend `a073c57` 通过 `4/4`。真实产品接入、组件库原生验收和正式发布仍未完成。

## 当前代码和产品基线

本次计划审查的代码基线是 `7a909545f738ba17303a8ab79e97f484533fbf4a`。Rune 与 Rune Kit Core 均固定为 `080b6271e3f0d3e15b2d7c0a718265217a6a8084`，项目测试工具链为 Rust `1.99.1`。

以下产品源码提交各有用途。RoamSend main 是产品主线参考，PR #9 是源码探针来源。Siftivra 当前源码复核快照已完成 G4.2 本地行为探针。

| 产品 | 探针基线或参考提交 | 已知边界 |
| --- | --- | --- |
| Siftivra | G3.3/G4.1 历史探针 `efebfc344ae18397d2c218ee18735858fd86b619`；G4.2 复核 `3a6e84c75670525e16d9d6bfe07bec06c2b6179e` | 当前快照共通过 `32/32`，包括独立合成 theme toggle 探针。结果不表示产品组件接入 |
| RoamSend | main 参考 `2a050cf6dfde11746c296f049b369288ab31b37d`；PR #9 规划快照 `a073c577be17219466dcbe7ea9cb049457611735` | 当前探针快照共通过 `4/4`。PR #9 仍处于 Rune 重构 R0 规划，没有 Rune 产品客户端 |

G3.3 与 G4.1 结果适用于当时固定的 Siftivra `efebfc344ae18397d2c218ee18735858fd86b619` 和 RoamSend `a073c577be17219466dcbe7ea9cb049457611735`。G4.2 已单独复核 Siftivra `3a6e84c75670525e16d9d6bfe07bec06c2b6179e`。需求与 API 对照见[G4.2 消费者控件复核](g42-consumer-controls.md)。

## 阶段状态

| 阶段 | 状态 | 依据和范围 |
| --- | --- | --- |
| G0–G2 | 历史工作完成 | 源码审查、复用实验、状态约定和 Gallery 已记录。原生失败记录仍有效 |
| G3.0 | 工程完成 | 首次 Windows CPU 视觉检查失败，在 G3.1 修复 UTF-8 处理并增加回归测试 |
| G3.1 | 工程完成 | 完成初始组件模块、状态测试和旧 API 兼容 |
| G3.2 | 工程完成 | 完成语义主题偏好和 Gallery 场景。产品色板迁移仍需产品审核 |
| G3.3 | 旧快照开发探针完成 | 候选组件提交是 `d6cbe264d1fae5b2d55b3f8d2134270f02bbd930`。候选锁不代表真实产品接入 |
| G4.1 | 组件工程验收完成 | [PR #4](https://github.com/bruceblink/rune-components/pull/4) head `9509760` 的[托管 CI 运行](https://github.com/bruceblink/rune-components/actions/runs/51334316018)三平台成功。该次验收代码树绑定到 `ed8817c` 与 `940a14d`。当前计划提交包含后续文档更新 |
| G4.2 | 完成 | Siftivra `32/32`、RoamSend `4/4`。已核对 action 与 toggle 语义的固定 Rune API。separator 对比度作为产品主题与边框角色记录，未进入组件 API 增量 |
| G4.3 | 未进入 | G4.2 没有发现待实现的公共 API 增量。只有后续消费者证据证明存在共同上游 API 缺口时，才重新评估 |
| G5 | 未开始 | 需要成对的实际产品接入、生产锁和原生验收 |

托管 CI 提供构建、无头测试和 CPU 视觉证据，不覆盖真实 IME、屏幕阅读器或设备性能。`940a14d` 的[独立 push 运行](https://github.com/bruceblink/rune-components/actions/runs/51357198738)因 macOS ARM64 runner 未能分配而失败。`ed8817c` 的[push 运行](https://github.com/bruceblink/rune-components/actions/runs/51360653388)最后记录于 2026-12-23 14:59 UTC，当时 Ubuntu 和 Windows 已成功，macOS 正在排队。该记录描述当时观察到的任务状态，不作为当前计划完成证据。G4.1 验收依据见[验收记录](g41-status-notice.md)。

本轮组件工作区以 Rust `1.99.1` 在 Apple Silicon macOS 复验。`cargo fmt --all -- --check`、严格 Clippy、workspace build、workspace test 和 Python 脚本单测均通过。Rust 单测为 `34/34`，Python 单测为 `12/12`。Gallery CPU 视觉复验覆盖本地化 `32` 场景、主题 `32` 场景和 Notice `16` 场景，共 `80/80`。组件源码与 Gallery 没有变化。`dc41f5b6` 现已记录一组 macOS ARM64 Rune Metal 后端下的 10 Hz 和 60 Hz 主机侧帧时间基线，以及同一组件基线下的 NSAccessibility 树检查。性能记录保留了一次未解释的长帧间隔。GPU 计时、输入到显示延迟、VoiceOver、IME、Windows、Linux 和 G5 验收仍见[原生平台手册](native-platform.md)。

## G4.2 复核结论

**复核结果** Siftivra 当前主题按钮使用带名称的 action 语义，并要求 Return 激活和始终保留在 Tab 顺序中。RoamSend 原型使用带 `aria-pressed` 的 toggle 语义，并会同步更新名称和图标。固定 Rune revision 的 `IconButton` 提供 label、help、disabled、`on_press` 和 pressed 状态。构建后返回的 Rune `El` 还允许设置 Return 和 Tab 行为。`theme_toggle` 包含 2 项 G4.2 检查和 5 项导入的 Siftivra 主题模块测试。交互检查确认合成 action 控件会更新 label/help、支持 Tab/Return/鼠标并保持普通 Button 节点。`.pressed(on)` 控件在 Runtime 辅助树中从 `Toggled::False` 转为 `Toggled::True`。测试未实例化 Siftivra 完整侧栏或产品适配器。完整结果和主题边框测量见[G4.2 消费者控件复核](g42-consumer-controls.md)。

Siftivra 测得浅色 separator 与 surface/sidebar 对比度均为 `1.35:1`。深色值分别为 `1.24:1` 与 `1.32:1`。文本 ordinary 颜色分别为 `17.10:1` 和 `13.74:1`，selected/pressed 文本对比度分别为 `5.08:1` 和 `6.52:1`。这组数值覆盖所测颜色组合。它没有评估完整产品控件的视觉或辅助技术结果。

G4.2 已确定复用 Rune Kit Core，不新增组件。Siftivra 产品实现、产品批准和实际接入仍由 Siftivra 项目单独处理。G3.3 与 G4.1 保留各自固定源码范围和测试结果。

## 后续阶段和并行事项

如果固定源码行为探针发现 Rune Kit Core 确实无法表达的共同语义，再评估 G4.3。先定状态约定、入口校验和旧 API 兼容性，然后实现 facade 映射，补充 Gallery 演示、可访问性检查和两个消费者源码探针。运行范围对应[验收标准](acceptance-standard.md)。实现不应重复 Rune Kit Core 的控件或布局能力。

下一步按[原生平台手册](native-platform.md)继续 Rune Components 窗口、IME、辅助技术、视觉和设备性能验收。每项结论记录源码、命令和平台证据。G4.2 本地源码探针不替代这些原生检查，也不替代 G5 的实际产品接入。

G5 开始前，两个产品必须能用相同、获批的 Rune 与组件提交构建。随后核对真实产品锁文件、许可证、发布清单和回滚步骤。G3.3 候选锁与 G4.1 本地源码探针不能作为生产验收。兼容规则见[版本策略](compatibility-policy.md)和[发布策略](release-policy.md)。

## 实施责任和失败处理

- 组件维护者固定来源版本，记录差异，设计状态 API，维护两个 crate、Gallery、探针和仓库内验收记录。
- 消费者维护者负责业务状态、授权、数据、产品语言、基础色板及产品界面批准。实际产品迁移需要两个产品分别评审。
- 审查者检查上游复用、接口兼容、无障碍语义、测试和来源范围。缺少已批准的产品语义时保留未完成状态。

本地或托管检查失败后，先记下失败提交、命令、平台和日志。确认失败来自实现、产品快照、测试前提或 runner 后，修正具体问题并重跑受影响的检查。runner 无法分配时记录为环境失败，不能写成检查通过。产品源码变化时，先审查差异并更新配对探针基线，再报告结果。

## 工程改进记录

Gallery 已从原先 1525 行的单文件拆分为独立职责模块。`main.rs` 现为 22 行启动与参数分发。主题和消费端数据、控件构建、Notice/场景渲染、交互模拟、原生窗口启动和 benchmark 均有独立源文件。测试移入核心组件和 Notice 测试模块，原有 Gallery 测试保留。当前 Gallery Rust 文件均少于 600 行，函数均不超过 120 行。

验收在 Rust `1.99.1`、macOS ARM64 完成。`cargo fmt --all -- --check`、`cargo clippy --locked --workspace --all-targets --features rune-components-gallery/visual --no-deps -- -D warnings` 和 `cargo test --locked --workspace --features rune-components-gallery/visual -- --test-threads=1` 均通过；workspace 测试为 `35/35`。`python3 scripts/verify_baseline.py --offline`、`python3 scripts/check_candidate_locks.py` 和 Python 脚本单测 `12/12` 通过。

Gallery CPU 视觉复验覆盖本地化 `32` 场景、主题 `32` 场景、Notice `16` 场景和交互 `4` 场景。与拆分前基线相比，`84/84` 张 PNG 字节完全相同，`84/84` 棵 JSON 树结构完全相同。默认 CLI 组合测试通过；`--bench` 输出的 `2250` 条样本在序号、组别和顺序上与基线一致，耗时不作比较。

macOS `27.2.1` ARM64 真窗检查使用带 Metal 和 Accessibility 支持的 Gallery，二进制 SHA-256 为 `620f2545654aa1a2e27ce6bde84f3f994bf0735923cc1fa0ac8362dfa0648ac1`。中文默认场景下，原生标题栏保持独立；AX 操作成功切换密度、切换 Siftivra 与 RoamSend 场景、切换 Kit 与 Wrapped 实现，并读到传输票据字段的辅助说明。该检查只覆盖这次窗口和操作，不代表 IME、VoiceOver、其他平台或设备性能验收，也不代表 G5 产品接入完成。

## 2026-12-26 G4.3 三消费对象增量

所有者明确将 PAP Rune 桌面与 Siftivra、RoamSend 纳入同一组件需求来源。现有 G3/G4 历史验收仍有效，不代表三个产品已接入。当前仅提取静态 StatusBadge 的已识别共同语义并保持已有 Rune/组件版本，不改变产品研发顺序。见 [G4.3 三消费者源码、组件决策和共同版本验收](g43-triad-status-badge.md)。G5 发布需三产品同一已发布组件版本、同一 immutable Rune/source、各自实际编译/测试/原生验收及扩展生产锁门禁，未完成则保持 unreleased。
