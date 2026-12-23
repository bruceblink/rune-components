# 开发计划索引

当前做到 G4.1 组件工程验收。G4.2 复核 Siftivra 和 RoamSend 的现行控件需求，先判断 Rune Kit Core 是否已能满足。阶段细节、来源快照和具体下一步见[设计与开发计划](01-design-development-plan.md)。

| 阶段 | 交付 | 状态和记录 |
| --- | --- | --- |
| G0–G2 | 源码审查、复用实验、初始状态约定、Gallery 和消费者探针 | 历史工作完成，原生失败记录保留。参考[组件规格](component-specification.md)和[原生平台手册](native-platform.md) |
| G3.0 | 独立 Workspace、许可证、固定依赖和基础工程检查 | 工程完成。首次 Windows CPU 视觉检查失败，UTF-8 修复和回归检查在 G3.1 完成。参考[验收标准](acceptance-standard.md) |
| G3.1 | 初始组件模块、状态测试、兼容旧 API | 工程完成，见[G3.1 工程记录](g31-component-engineering.md) |
| G3.2 | 语义主题偏好、语言场景、交互 Gallery | 工程完成。产品主题迁移仍需产品确认，见[G3.2 设计记录](g32-theme-gallery.md) |
| G3.3 | 两消费者不可变候选和固定源码探针 | 旧源码快照探针通过。候选不具生产资格，Siftivra 更新后待复验，见[G3.3 验收记录](g33-paired-consumers.md) |
| G4.1 | 常驻状态提示 Notice、Gallery 和两消费者本地探针 | 组件工程验收完成。原生验收和真实产品接入仍未完成，见[G4.1 设计及验收记录](g41-status-notice.md) |
| G4.2 | 核对现行消费者需求，决定复用上游、增加封装或暂缓 | 当前工作。先确认来源差异和 Rune Kit Core 的既有能力 |
| G4.3 | 只有证据表明需要共用封装时，才实现组件增量 | 条件性阶段，尚未确定组件 |
| G5 | 两产品实际接入、原生设备和正式发布验收 | 未开始 |

反馈与控件、导航与布局、数据视图、浮层、移动和流式场景仍是 G4 的需求来源。它们没有对应的预设组件或交付排期。原生复核和设备准备与 G4 开发并行，按[原生平台手册](native-platform.md)记录。通用验收要求见[验收标准](acceptance-standard.md)。
