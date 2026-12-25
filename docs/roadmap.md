# 开发计划索引

G4.2 消费者控件复核已完成。Siftivra 当前快照 `3a6e84c` 的本地探针为 `32/32`。RoamSend `a073c57` 的本地探针为 `4/4`。Rune Kit Core 的 `IconButton` 表达已审阅的 action 与 toggle 语义。当前没有新增公共 API。RoamSend `main` 提交 `c31c9e8` 在 `experiments/rune-r0/` 加入隔离探针，并使用未发布的 Rune Components `0.1.0` 候选。macOS ARM64、Rust 1.99.1 下的干净检出和本地复跑通过 4 项测试、严格 Clippy、构建、headless 与原生检查。托管 workflow 结果尚未核验。整体 R0 仍未验收。探针不代表生产客户端接入。组件库其他原生检查和 G5 产品集成仍未完成。详见[设计与开发计划](01-design-development-plan.md)和[RoamSend R0 实验记录](https://github.com/bruceblink/roamsend/blob/c31c9e8d5806a977d4c51954f718e2a6dc32a8a1/experiments/rune-r0/README.md)。

| 阶段 | 交付 | 状态和记录 |
| --- | --- | --- |
| G0–G2 | 源码审查、复用实验、初始状态约定、Gallery 和消费者探针 | 历史工作完成，原生失败记录保留。参考[组件规格](component-specification.md)和[原生平台手册](native-platform.md) |
| G3.0 | 独立 Workspace、许可证、固定依赖和基础工程检查 | 工程完成。首次 Windows CPU 视觉检查失败，UTF-8 修复和回归检查在 G3.1 完成。参考[验收标准](acceptance-standard.md) |
| G3.1 | 初始组件模块、状态测试、兼容旧 API | 工程完成，见[G3.1 工程记录](g31-component-engineering.md) |
| G3.2 | 语义主题偏好、语言场景、交互 Gallery | 工程完成。产品主题迁移仍需产品确认，见[G3.2 设计记录](g32-theme-gallery.md) |
| G3.3 | 两消费者不可变候选和固定源码探针 | 旧源码快照探针通过。候选不具生产资格。当前 Siftivra 快照已由 G4.2 单独复验，见[G3.3 验收记录](g33-paired-consumers.md) |
| G4.1 | 常驻状态提示 Notice、Gallery 和两消费者本地探针 | 组件工程验收完成。原生验收和真实产品接入仍未完成，见[G4.1 设计及验收记录](g41-status-notice.md) |
| G4.2 | 核对现行消费者需求，决定复用上游、增加封装或暂缓 | 已完成。`IconButton` 能表达两个已审阅的主题按钮语义，见[G4.2 控件复核](g42-consumer-controls.md) |
| G4.3 | 仅在复用证据充分时增加组件 | 三消费者静态 StatusBadge 候选，见[G4.3 设计与兼容评估](g43-triad-status-badge.md)；保留原有门禁，不宣称产品集成通过 |
| G5 | 三产品实际接入、原生设备和正式发布验收 | 未开始；须扩展原双锁发布门禁，三方共同固定版本实测后才发布 |

RoamSend R0 的本地干净检出与 `main` 复跑已经通过。整体 R0 仍须满足全部退出条件，包括核验托管 workflow 结果。在此之前，不标记 R0 完成，也不开始依赖它的 R1。R0、R1、R2 和 R3 完成后，R4 才将 Notice 接入真实 Rune 工作区 ViewState。R5 再用 sendmer 事件驱动 Progress 和传输结果，并完成双真实端点验证。反馈控件、导航、数据视图、浮层、移动和流式场景是后续需求来源，目前没有预设组件。组件库其余原生验收按[原生平台手册](native-platform.md)继续。G5 还要求两个应用构建、使用同一获批组件版本并通过产品验收。通用标准见[验收标准](acceptance-standard.md)。
