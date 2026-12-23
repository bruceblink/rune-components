# 架构设计

## 易混淆术语和名称规则

| 术语 | 中文名称 | 负责内容 | 不包含 |
| --- | --- | --- | --- |
| Host application | 宿主应用 | 持有产品数据、业务状态、授权、异步任务与窗口 | 不把产品流程放进组件库 |
| `rune-component-contracts` | 组件状态约定库 | 提供独立于 Rune 的状态、语言和主题类型 | 不处理窗口、焦点或事件循环 |
| `rune-components` | 组件门面 | 校验外部显示参数，构造 Rune `El`，映射产品主题 | 不复制编辑器、渲染器或产品页面 |
| Rune Kit Core | 上游组件核心 | 提供控件和主题指标 | 不持有产品状态或品牌色 |
| Rune | 界面运行时 | 负责编辑、布局、事件循环、窗口和渲染 | 不验证产品授权或业务完成结果 |
| Gallery | 组件演示应用 | 运行合成交互、CPU 视觉与原生窗口场景 | 不代表产品实际页面 |
| Source probe | 产品源码探针 | 在固定源码快照中检查组件语义是否适用 | 不证明生产集成或品牌批准 |

固定 API 和类型名保持英文拼写。本文中的 `disabled`、`busy`、`ReadOnly`、`Measured`、`Verified`、`Static`、`Polite` 和 `Assertive` 各自表示不同的状态或策略，不能从外观颜色推断授权、文本能否编辑、业务完成或辅助技术播报。

## 组件关系

下图表示主要源码依赖，不列出全部边。箭头标签说明依赖如何使用。

```mermaid
flowchart TD
    Host[宿主应用] -->|调用 API| Facade[组件门面]
    Host -->|使用状态类型| Contracts[组件状态约定库]
    Facade -->|读取类型| Contracts
    Facade -->|构建控件| Kit[Rune Kit Core]
    Facade -->|构造 El| Rune[Rune]
    Kit -->|调用 Rune| Rune
    Gallery[Gallery] -->|演示组件| Facade
    Probe[产品源码探针] -->|核对产品语义| Facade
```

这些箭头表示构建时依赖。运行时由宿主调用组件 API，组件门面返回 `El` 供 Rune 更新和绘制。Gallery 和源码探针消费组件门面，组件库不依赖它们。

## 一次交互的数据流

1. 宿主从业务模型和用户偏好得出显示状态。宿主提供已翻译的 label、消息和产品色板，并负责工作队列、网络、文件和持久化。
2. 宿主构造 `ButtonState`、`InputState`、`ProgressState`、`NoticeState` 或 `SemanticTheme`。依赖无关类型定义在 `rune-component-contracts`。
3. 组件门面校验外部字符串或主题输入，将显示状态映射到 Rune Kit Core 控件和 Rune `El`。它不替宿主持有业务数据。
4. Rune 管理编辑、焦点、键盘、窗口和绘制，并把交互回调交给宿主。
5. 宿主在敏感操作的回调入口重新判断授权和业务状态，再启动异步操作并更新模型。更新后的状态再次进入组件门面生成视图。

Button 的 `enabled` 和 `busy` 让控件表现清楚并阻止重复点击，但不能替代宿主授权。TextInput 使用宿主持有的 `TextEdit`，编辑事件按宿主提供的 lens 写入状态。Progress 只显示宿主给出的计数和验证结果。`Measured { done, total }` 的 100% 不会自动改成 `Verified`。Notice 使用宿主提供的消息和播报策略，不决定何时发送或清除消息。

## 错误与语义边界

- `ProgressState::measured` 和渲染入口拒绝 `total == 0` 或 `done > total`，返回 `ProgressError`。
- `SemanticTheme::validate` 拒绝无效尺寸和不满足关键不透明颜色对比要求的输入。`theme_kit`、`themed_kit`、`view_theme_kit` 返回 `ThemeError`。调用者需保留并处理失败。
- `notice` 和 `notice_with_locale` 拒绝空白 key 或消息并返回 `NoticeError`。Tone 与公告策略分别处理。
- Button 禁用和输入框只读状态不会更改产品模型。授权、业务验证和保存失败由宿主处理，并转成新的显式显示状态。

Rune Kit Core 保持控件的视觉、布局和可访问节点实现。组件门面不使用额外渲染器，不在帧循环执行 I/O。主题值从产品自己的不透明色板映射而来，组件库不拥有品牌色。对比度检查能检测选定的颜色组合，不能替代实际窗口、输入法、屏幕阅读器和设备验收。

## 依赖与发布范围

`rune-component-contracts` 保持无依赖。Rune 与 Rune Kit Core 在同一个完整 Git revision。`rune-components` 与 contracts 使用相同版本、同一提交树。Gallery 的 `test-hooks` 和 `frame-profile` 不进入默认组件库依赖。主题适配器留在 `rune-components`，只有实际的独立复用边界出现后才拆成新 crate。

产品使用的提交、依赖锁和未完成验收状态见[版本策略](compatibility-policy.md)、[产品源码验证](../integration/README.md)与[设计开发计划](01-design-development-plan.md)。API 细节见[组件规格](component-specification.md)。
