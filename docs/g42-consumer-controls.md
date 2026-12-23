# G4.2 消费者控件复核

更新时间：2026-12-24

本记录比较 Siftivra 的当前主题按钮、RoamSend 已批准原型中的主题按钮，以及固定 Rune revision `080b6271e3f0d3e15b2d7c0a718265217a6a8084` 提供的 `IconButton`。Siftivra 产品源码基线为 `3a6e84c75670525e16d9d6bfe07bec06c2b6179e`，RoamSend 主线参考为 `2a050cf6dfde11746c296f049b369288ab31b37d`，PR #9 的规划快照为 `a073c577be17219466dcbe7ea9cb049457611735`。

本仓库只验证组件行为和源码适配范围。Siftivra 和 RoamSend 的产品代码、界面与产品接入由各自产品负责人维护。

## 产品行为

Siftivra 的侧栏将主题切换按钮放在品牌标题同行。按钮为 `36×36pt`，焦点顺序允许 Tab 到达。名称随当前主题改变，图标表示切换目标。宿主持有 `Appearance` 并处理按下事件。Siftivra 当前在返回的 Rune `El` 上设置 `.press_on_return()` 和 `.tab_always(true)`。[侧栏实现](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/apps/desktop/src/ui_sidebar.rs#L15-L43)和[桌面验收记录](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/docs/ui/53-sidebar-theme-and-reader-layout.md)说明了界面位置和交互行为。

RoamSend PR #9 第 9 节仍处于 R0 规划。其主题按钮只出现在 HTML 原型中。原型随状态切换图标和 `aria-label`，并更新 `aria-pressed`。RoamSend 尚无基于 Rune 的产品客户端。[R0 规划](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/docs/MAINLINE.md#L379)、[主题按钮标记](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/prototypes/native-transfer-workspace/index.html#L22)和[原型行为](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/prototypes/native-transfer-workspace/app.js#L33-L46)只作为设计需求线索。

## Rune Kit Core 覆盖情况

Rune Kit Core 的 `IconButton` 已覆盖这两种按钮语义。

- `IconButton::label` 和 `help` 提供图标按钮的可访问名称与说明。`on_press` 将动作交回宿主。宿主仍管理主题状态、图标、文案和持久化。
- `.size_px(36.0, 36.0)` 可以表达 Siftivra 的按钮尺寸。`control_size`、variant 和 skin 提供样式选择。宿主负责将产品色板映射到 `Kit`。
- `.pressed(on)` 将控件按 toggle button 生成，并由 Rune Kit Core 暴露按下状态。无 `pressed` 值时保留 action button 语义，符合 Siftivra 随当前状态更新动作名称的用法。
- `.press_on_return(true)` 在构建器上打开 Return 激活。`.build(&kit)` 返回 Rune `El` 后，可继续调用 Rune `.tab_always(true)` 保留 Siftivra 所需的 Tab 顺序。
- `.disabled(true)` 和 `.aria_disabled(true)` 表达不可用状态。消费者需自行把业务中的忙碌状态映射为正确的控件状态和可访问说明。当前两处主题切换设计没有提出异步忙碌状态。

上游实现与 parity tests 位于固定 Rune revision 的 [IconButton](https://github.com/anomalyco/rune/blob/080b6271e3f0d3e15b2d7c0a718265217a6a8084/crates/rune-kit-core/src/controls/actions/icon_button.rs) 和 [actions parity tests](https://github.com/anomalyco/rune/blob/080b6271e3f0d3e15b2d7c0a718265217a6a8084/crates/rune-kit-core/src/controls/actions_parity_tests.rs)。上游源码还覆盖禁用控件的键盘激活边界。

## 结果与边界

两个主题按钮需求分别使用 action button 和 pressed toggle button。Rune Kit Core `IconButton` 已提供两种语义，本轮无需增加公共组件或 facade API。组件库不接管宿主的 `Appearance`、主题持久化、图标切换、产品文案或侧栏布局。

Siftivra 深色主题的 separator 和 button surface 颜色不同，产品主题源码分别设置 OKLCH lightness `0.317953` 和 `0.251994`。旧探针要求 separator 不是全不透明。历史主题值的 alpha 是 `0.055`，当前源码值为 `1.0`。浅色源码值为 `0.13`。按实际叠色后的表面计算，浅色 separator 与 surface/sidebar 对比度均为 `1.35:1`。深色分别为 `1.24:1` 和 `1.32:1`。本轮测量均低于 `3:1`。

首次以 Siftivra `3a6e84c` 运行旧 `actual_theme_contract_audit` 时，源码成功编译，测试因旧的深色透明度断言而失败。现在共享主题审计按候选名称检查对应源码，当前 Siftivra 和历史 Siftivra 分别通过 `1/1`。当前 Siftivra `lib` 测试为 `13/13`。Notice 目标为 `12/12`，其中 11 项来自 Siftivra 的 `design_system` 和 `ui_kit` 模块测试，另 1 项来自 Notice 探针。RoamSend 当前 PR #9 快照的本地基线为 `3/3`，Notice 目标为 `1/1`。

`theme_toggle` 测试通过 `7/7`。其中两项是 G4.2 检查，分别验证 IconButton action/toggle 交互语义和主题对比度。其余五项来自固定 Siftivra 主题测试。交互检查用宿主 `Appearance` 更新 label 和 help，支持 Tab、Return 和鼠标激活，并保留普通 Button 语义。`.pressed(on)` 控件在 Runtime 辅助树中从 `Toggled::False` 更新为 `Toggled::True`。

该测试只导入 Siftivra `ThemeTokens` 和 `Appearance`，再以合成宿主 Rune Runtime 比较 `IconButton`。它没有实例化完整 Siftivra 侧栏或产品适配器。低 separator 对比度只适用于该边框和有效表面组合。产品图标、键盘焦点和实际窗口仍需各自判断。本轮结论是 Rune Kit Core 覆盖已测试的行为语义，separator 色值属于产品主题与边框角色问题。

本地消费端行为探针的命令和结果由[源码验证说明](../integration/README.md)记录。历史 G3.3 与 G4.1 的结果绑定原有的 Siftivra `efebfc344ae18397d2c218ee18735858fd86b619` 和 RoamSend `a073c577be17219466dcbe7ea9cb049457611735`。
