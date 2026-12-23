# Rune Components 设计与开发计划

更新日期：2026-12-23

**当前进度** G4.1 组件工程验收已完成。首要工作是 G4.2 来源复核，检查 Siftivra 新版与 RoamSend 现有规划，再决定复用 Rune Kit Core、增加封装或暂缓。真实产品接入、原生验收和正式发布仍未完成。

## 当前代码和产品基线

本次计划审查的代码基线是 `ed8817ca8e2a6d7e6b0792ade6ce3914b128bcb9`。Rune 与 Rune Kit Core 均固定为 `080b6271e3f0d3e15b2d7c0a718265217a6a8084`，项目测试工具链为 Rust `1.99.1`。

以下 Siftivra 提交分别记录探针基线和只读审查快照。RoamSend 的 main 仅作产品主线参考，PR #9 的提交才是源码探针来源。

| 产品 | 探针基线或参考提交 | 已知边界 |
| --- | --- | --- |
| Siftivra | 探针基线 `efebfc344ae18397d2c218ee18735858fd86b619`；2026-12-23 只读审查快照 `1a95f062e023ca492dc94dd7a23aff787d917b86` | 只读审查快照比探针基线多 18 个提交，没有对应探针验收记录 |
| RoamSend | main 参考 `2a050cf6dfde11746c296f049b369288ab31b37d`；PR #9 探针 `a073c577be17219466dcbe7ea9cb049457611735` | 截至 2026-12-23，PR #9 仍是 Rune 重构规划，没有实现 Rune 产品客户端 |

现有 Siftivra G3.3 和 G4.1 本地探针只针对 `efebfc344ae18397d2c218ee18735858fd86b619`。2026-12-23 的 `1a95f06` 只读审查发现主题和按钮状态差异。来源细节与复验步骤见[产品源码验证](../integration/README.md)。先审查新的产品提交，再成对更新来源检出和测试断言。只有新的探针在两个固定产品提交上都通过，才能把新来源记录为已验证。

## 阶段状态

| 阶段 | 状态 | 依据和范围 |
| --- | --- | --- |
| G0–G2 | 历史工作完成 | 源码审查、复用实验、状态约定和 Gallery 已记录。原生失败记录仍有效 |
| G3.0 | 工程完成 | 首次 Windows CPU 视觉检查失败，在 G3.1 修复 UTF-8 处理并增加回归测试 |
| G3.1 | 工程完成 | 完成初始组件模块、状态测试和旧 API 兼容 |
| G3.2 | 工程完成 | 完成语义主题偏好和 Gallery 场景。产品色板迁移仍需产品审核 |
| G3.3 | 旧快照开发探针完成 | 候选组件提交是 `d6cbe264d1fae5b2d55b3f8d2134270f02bbd930`。候选锁不代表真实产品接入 |
| G4.1 | 组件工程验收完成 | [PR #4](https://github.com/bruceblink/rune-components/pull/4) head `9509760` 的[托管 CI 运行](https://github.com/bruceblink/rune-components/actions/runs/51334316018)三平台成功。其 Git 树与 `940a14d` 和本次代码基线相同 |
| G4.2 | 进行中 | 对照当前消费者源码、现有组件和 Rune 上游能力，作出范围决定 |
| G4.3 | 条件性建议 | 只有已验证的重复实现需要公共薄封装时才进入组件实现 |
| G5 | 未开始 | 需要成对的实际产品接入、生产锁和原生验收 |

托管 CI 是构建、无头测试和 CPU 视觉证据。它不表示真实窗口、系统 IME、屏幕阅读器或设备性能已通过。`940a14d` 的[独立 push 运行](https://github.com/bruceblink/rune-components/actions/runs/51357198738)因 macOS ARM64 runner 未能分配而失败。`ed8817c` 的[push 运行](https://github.com/bruceblink/rune-components/actions/runs/51360653388)在 2026-12-23 14:59 UTC 的检查记录中，Ubuntu 和 Windows 已成功，macOS 仍在排队。检查记录见 [G4.1 验收记录](g41-status-notice.md)。

## G4.2 执行顺序

**进入条件** G4.1 组件工程和当前仓库本地验证已通过。Siftivra 来源差异已识别，但尚未针对 `1a95f06` 运行探针。先审阅新提交，成对更新两个消费者检出和探针断言。只有两组复验都通过后，才能将新来源和结果记为通过。

1. 在干净检出中审阅 Siftivra 从 `efebfc3` 到 `1a95f06` 的 18 个提交，检查按钮语义和深色 separator 的职责。[新版按钮适配器](https://github.com/bruceblink/Siftivra/blob/1a95f062e023ca492dc94dd7a23aff787d917b86/apps/desktop/src/ui_kit/mod.rs#L100-L137)显示显式无障碍名称，并传递 selected/pressed 及 disabled、focus 语义。[新版 `status_notice`](https://github.com/bruceblink/Siftivra/blob/1a95f062e023ca492dc94dd7a23aff787d917b86/apps/desktop/src/ui_kit/mod.rs#L158-L178)使用 separator 作边框，focus ring 使用独立的 focus 色。和[对应产品源码](https://github.com/bruceblink/Siftivra/blob/1a95f062e023ca492dc94dd7a23aff787d917b86/apps/desktop/src/design_system.rs#L138-L162)对照，并核验有效表面上的 3:1 控件边框对比度。
2. 对照 Rune Kit Core 已有的[`IconButton`](https://github.com/anomalyco/rune/blob/080b6271e3f0d3e15b2d7c0a718265217a6a8084/crates/rune-kit-core/src/controls/actions/icon_button.rs#L46-L62) API，确认它是否已覆盖 Siftivra 实际需要的名称、pressed/selected、忙碌或禁用状态及键盘焦点。只有在固定源码测试验证了缺口时才设计 facade。
3. 检查 RoamSend [PR #9 的 R0 规划](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/docs/MAINLINE.md#L379)及现有状态模型，分别标记已实现和规划中的内容。RoamSend 的[主题切换按钮](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/prototypes/native-transfer-workspace/index.html#L22)只在原型中使用 aria-label 与 aria-pressed。现有传输阶段探针渲染合成 Notice。
4. 如果两个消费者呈现同一稳定需求，或一个明确通用的需求同时存在 Rune Kit Core 上游缺口，提出最小薄封装。若上游现有 API 能表达需求则直接复用；若共同语义不成立或产品批准、状态证据不足则记录并暂缓。
5. 固定所选产品源码提交并成对运行源码检查和两个消费者测试，确认更新后的断言通过。记录来源、测试和任何剩余的产品差异。

G4.2 的结果可以是继续复用上游、提出 G4.3 组件方案或暂缓。对 Siftivra 或 RoamSend 产品仓库的改动不属于此仓库工作。G3.3 与 G4.1 记录各自固定源码的探针结果。审查更新后的产品提交时，单独记录其测试结果。

## 后续阶段和并行事项

如果 G4.2 证明需要组件库 API，再进入 G4.3。先定状态约定、入口校验和旧 API 兼容性，然后实现 facade 映射，补充 Gallery 演示、可访问性检查和两个消费者源码探针。运行范围对应[验收标准](acceptance-standard.md)。实现不应重复 Rune Kit Core 的控件或布局能力。

G4.2 复核期间可以并行准备原生平台检查。按[原生平台手册](native-platform.md)逐项记录实际窗口、IME、辅助技术、视觉和性能。每个结论附源码、命令和平台证据。原生记录不能替代生产产品接入，源码探针也不能替代原生检查。

G5 开始前，两个产品必须能用相同、获批的 Rune 与组件提交构建。随后核对真实产品锁文件、许可证、发布清单和回滚步骤。G3.3 候选锁与 G4.1 本地源码探针不能作为生产验收。兼容规则见[版本策略](compatibility-policy.md)和[发布策略](release-policy.md)。

## 实施责任和失败处理

- 组件维护者固定来源版本，记录差异，设计状态 API，维护两个 crate、Gallery、探针和仓库内验收记录。
- 消费者维护者负责业务状态、授权、数据、产品语言、基础色板及产品界面批准。实际产品迁移需要两个产品分别评审。
- 审查者检查上游复用、接口兼容、无障碍语义、测试和来源范围。缺少已批准的产品语义时保留未完成状态。

本地或托管检查失败后，先记下失败提交、命令、平台和日志。确认失败来自实现、产品快照、测试前提或 runner 后，修正具体问题并重跑受影响的检查。runner 无法分配时记录为环境失败，不能写成检查通过。产品源码变化时，先审查差异并更新配对探针基线，再报告结果。

## 工程改进记录

本次代码基线的 Gallery 位于 `apps/gallery/src/main.rs`，约 1528 行，`gallery_view` 超过 120 行。修改 Gallery 前先按场景构造、交互渲染、命令行入口和测试职责拆分。保留公开运行参数、渲染场景、测试结果和无障碍树行为，并逐项核对后再移除旧实现。
