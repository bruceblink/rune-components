# 产品设计

Rune Components 为独立的 Rust 原生 UI 产品提供小型、可复用的组件门面。首批消费者为 Siftivra、RoamSend 和 PAP。目标是让交互状态和辅助语义明确，同时减少重复控件状态与主题适配。PAP 当前只存在未验收 Rune 候选，详见 [G4.3 三消费者源码与版本兼容评估](g43-triad-status-badge.md)。

## 消费者场景

Siftivra 有刷新、搜索、表单输入、进行中和连接状态等交互。用户需能判断操作是否处理中、输入框是否可用，以及当前状态消息表示什么。产品继续提供自己的文字、基础色板、路由和业务动作。当前 Siftivra 主线仍由产品适配器绘制状态通知；组件库源码探针尚未合入该产品。主题切换使用放在侧栏品牌同行的 `36×36pt` 按钮，名称、图标和主题动作由宿主提供。[当前主线组件适配器](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/apps/desktop/src/ui_kit/mod.rs)和[主题按钮](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/apps/desktop/src/ui_sidebar.rs#L15-L43)

RoamSend `main` 提交 `c31c9e8d5806a977d4c51954f718e2a6dc32a8a1` 保留 NSH 生产客户端，并加入独立的 Rune R0 探针。探针固定 Rune 与 Rune Kit Core revision `080b6271e3f0d3e15b2d7c0a718265217a6a8084`，以及未发布的 Rune Components `0.1.0` 候选 `bc7a5291bcbfc8a2a7564adae6aaf68c41b417f2`。它使用真实 Tokio worker 更新 Notice。`42` 是合成结果。探针不连接 sendmer，也不代表生产客户端已经接入。[RoamSend main R0 实验记录](https://github.com/bruceblink/roamsend/blob/c31c9e8d5806a977d4c51954f718e2a6dc32a8a1/experiments/rune-r0/README.md)

干净检出和 `main` 本地复跑均通过格式、锁定依赖图、检查、4 项测试、严格 Clippy、构建、headless 和 Metal native 检查。Cargo stderr 诊断回归也通过。托管 workflow 结果尚未核验。整体 R0 仍未验收。完成 R0、R1、R2 和 R3 后，RoamSend 才能将 Notice 接入真实 Rune 工作区 ViewState。后续再将实际 sendmer 进度、停止、失败和已验证结果映射到 Progress 与 Notice。产品改造沿用现有票据长度限制、显式剪贴板操作和历史记录不保存 bearer ticket 的规则。

Sip 将外观入口固定在侧栏底部。它不随内容滚动。借鉴这项布局时，快捷切换和“跟随系统／配色”菜单都应提供清楚、可发现的键盘入口。列表操作留在列表工具栏。阅读操作留在详情工具栏。导航选中项和当前阅读项分别用视觉状态与辅助技术状态表示。此规则不改变 Siftivra 的按钮位置，也不要求新增 Rune 公共 API。[Sip](https://github.com/joeseesun/sip)

这些场景都要求清楚的状态文字与可访问语义。Button 不会授权操作，TextInput 不代替产品校验，Progress 不声明领域验证成功。Notice 的语气和播报策略由宿主分别设置。共享控件应改善状态说明与行为一致性，不决定页面布局或品牌样式。

## 组件和用户可见结果

- Button 将主次意图、忙碌、禁用和 toggle 状态呈现给 Rune Kit Core。用户能看到控件状态，宿主仍在回调中核验权限和当前业务状态。
- TextInput 由 Rune 管理文字编辑和 IME 会话。用户可输入或读取文字，产品提供 `TextEdit`、字段名称、语言、方向和校验状态。
- Progress 区分 `Unknown`、`Measured` 和 `Verified`。显示达到 100% 不会误示为产品已验证。
- Notice 提供 Info、Success、Warning、Error、Offline 五种可见语气，并独立选择 `Static`、`Polite`、`Assertive` 公告策略。离线文案说明实际影响，不让用户只凭颜色判断。
- Theme 将产品提供的不透明语义颜色和系统偏好映射到 Rune Kit Core。密度和文字大小适配不能绕过系统的对比度或动态效果偏好。

## 责任边界和复用理由

宿主应用持有产品数据、业务状态、授权、异步任务、持久化、文案和基础色板。组件库定义可复用状态，校验字符串或主题输入，把状态映射给 Rune Kit Core，并返回 Rune `El`。Rune 管理布局、绘制、键盘、焦点和编辑会话。

先使用 Rune 和 Rune Kit Core 已有控件，再考虑薄包装。当两个产品的状态语义相同，但宿主重复编写同类的状态到控件映射时，共享 API 可以减少重复并复用状态测试。产品自己的品牌颜色、票据规则、搜索操作、网络请求和文件处理继续由产品实现。组件不创建渲染器、不在帧循环做 I/O，也不包含页面、通知队列或业务流程。

`rune-component-contracts` 保持独立于 Rune。主题适配器留在 `rune-components`，因为目前没有第二个独立复用边界。Gallery 只展示参考映射，不能批准产品视觉。`test-hooks` 和 `frame-profile` 只进入 Gallery 或专项检查，不进入默认组件库依赖。

## 何时新增或暂缓

只有在下列需求条件至少一项成立，且 Rune 与 Rune Kit Core 的现有能力缺口已由源码和行为用例验证后，才提出公共组件。两个产品存在同类稳定状态映射，或一个场景可明确复用于多个产品。薄封装还需保留各自的产品样式和业务责任。只存在于一个消费者的产品流程、未批准的视觉色彩或已由 Rune Kit Core 满足的需求，应留在产品或直接复用上游。

设计依据来自固定产品源码和同一 Rune revision 下的组件测试。新增组件前需证明具体重复被减少，并为状态与错误保留独立测试、Gallery 场景、可访问语义和配对源码探针。用源代码变更和通过的行为用例比较复用结果。组件数量、Gallery 截图数量和源码探针通过都不能单独表示产品已集成。

当前产品源码提交、组件状态和未完成验收见[设计开发计划](01-design-development-plan.md)与[产品源码验证](../integration/README.md)。公共 API 见[组件规格](component-specification.md)。
