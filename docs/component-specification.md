# 组件规格与公共 API

本规格覆盖组件库当前 `0.1.0` 未发布开发版中的 Button、TextInput、Progress、Notice 和主题适配。`rune-component-contracts` 定义与渲染无关的状态和主题类型。`rune-components` 公开 Rune `El` 组件，并委托 Rune Kit Core 绘制和处理交互。

## 兼容约定

`rune_components` 和 `rune_component_contracts` 的根路径导出与模块路径都可用。G3.1、G3.2 和 G4.1 增加的入口是增量 API。当前开发版保留已验证的函数、结构体、状态含义和默认视觉结果。必要的破坏性变化须另行说明和验证。主题适配仍在 `rune-components`，因为尚无第二个需要独立主题 crate 的接入边界。

## Button

`rune_component_contracts::button::ButtonState` 保存 `enabled`、`busy` 和可选的 `toggled`。`ButtonState::new(enabled)` 默认不忙碌且不 toggle。`ButtonState::accepts_activation` 在启用且不忙碌时返回 `true`。组件把状态映射给 Rune Kit Core Button。busy 使用 Loading 变体并阻止触发。`Intent` 决定 Submit、Neutral 或 Danger 样式。可见的禁用状态和回调不负责授权，宿主仍须在操作入口重新核验业务权限和状态。

根导出保留 `button` 与 `button_with_intent`。`button_with_presentation` 增加 `ControlSize` 与可选 help。默认 intent 为 `Secondary`，尺寸为 `Regular`，无 help。状态和交互测试见 [`crates/contracts/tests/consumers.rs`](../crates/contracts/tests/consumers.rs) 与 [`apps/gallery/src/main.rs`](../apps/gallery/src/main.rs)。

## TextInput

宿主持有 Rune `TextEdit` 和产品文本状态。Rune 管理控件焦点与 IME 编辑会话。`InputState` 表示 `Editable`、`ReadOnly` 或 `Disabled`，并带有 `invalid` 和 `required`。禁用输入框不可聚焦。只读输入框仍可聚焦和复制内容，但不能编辑。

保留 `input`、`input_with_options`、`input_with_presentation` 以及原有 `InputOptions`、`InputPresentation` 字段。默认无 placeholder 或 description。G3.1 增加 `InputConfig`、`InputWidth` 和 `input_with_config`。宽度默认为 `KitDefault`，或选择 `Fill` 跟随父布局。`InputPresentation` 可设置 Rune `Direction::{Auto, Ltr, Rtl}` 和 `Locale`。省略方向时保留 Rune 继承方向，省略语言时不添加语言元数据。`Locale::from_tag` 只接受 `en`、`zh-Hans`、`zh-Hant`、`ja` 四个参考标签，并忽略 ASCII 大小写，不执行通用 BCP 47 协商。宿主负责产品语言协商和产品级验证。

此 API 配置 Rune 原生编辑器，不保存第二份文本、不提交表单，也不代替产品校验。编辑场景包括 IME 预编辑、提交、取消、重转换、阿拉伯文与拉丁文混排、组合字符和 emoji。完整 RTL 页面、真实系统输入法和辅助技术仍需单独验收。固定 Rune revision `080b6271e3f0d3e15b2d7c0a718265217a6a8084` 的能力依据是 [`Direction`](https://github.com/anomalyco/rune/blob/080b6271e3f0d3e15b2d7c0a718265217a6a8084/crates/rune-text-types/src/direction.rs)、[`El` direction](https://github.com/anomalyco/rune/blob/080b6271e3f0d3e15b2d7c0a718265217a6a8084/crates/rune-el/src/el/direction.rs) 与 [`TextInput.dir`](https://github.com/anomalyco/rune/blob/080b6271e3f0d3e15b2d7c0a718265217a6a8084/crates/rune-kit-core/src/controls/text_input/input.rs)。

## Progress

`ProgressState` 有 `Unknown`、`Measured { done, total }` 和 `Verified` 三种状态。`ProgressState::measured` 拒绝零总量并返回 `ProgressError::ZeroTotal`，拒绝 `done > total` 并返回 `ProgressError::Excess`。`fraction` 对 Unknown 返回 `None`，对有效测量返回浮点显示比例。`is_fully_measured` 使用整数比较。`done == total` 只表示测量完成，不会转换为 `Verified`。

根导出保留 `progress` 和状态的英语 `value_text()`，并提供 `progress_with_locale`、`ProgressState::value_text_for`。`ProgressMessage` 区分 `Unknown`、`Counts`、`Percent`、`AwaitingVerification` 和 `Verified`。组件参考文案支持英语、简体中文、繁体中文和日语，计数与百分号使用 ASCII 形式。`u64::MAX - 1` / `u64::MAX` 的浮点比例会舍入为 `1.0`，但整数状态未完成，消息仍为 `Percent(99)`。产品提供 label 和真实业务验证状态。

`ProgressError` 和 `ThemeError` 均实现标准 `Display` 与 `std::error::Error`。产品使用返回 `Result` 的 `progress`、`progress_with_locale`、`theme_kit`、`themed_kit` 或 `view_theme_kit`，并处理失败。`kit(ThemeSpec)` 只为 Gallery 参考场景提供便利，假定传入主题有效，无效主题会 panic，不作为产品动态主题入口。

## Notice

`NoticeTone` 将 `Info`、`Success`、`Warning`、`Error`、`Offline` 与 `NoticeAnnouncement` 分开。`NoticeState::default()` 为 `Info` 与 `Static`。Tone 表示可见语气，不能自动决定辅助技术公告级别。错误也不会自动变成 Assertive。

根导出提供 `notice` 和 `notice_with_locale`。宿主传入已翻译的可见文案、稳定 key、明确的 `NoticeState` 和 `Kit`。key 或 message 为空白时分别返回 `NoticeError::BlankKey` 和 `NoticeError::BlankMessage`。`Static` 映射为 `note`，`Polite` 映射为 `status`，`Assertive` 映射为 `alert`。Offline 使用中性色，因为消费者尚未批准独立离线色板。组件不保存消息、不安排更新，不包含队列、计时器、重试或 I/O。

## 主题与系统偏好

`SemanticTheme` 使用产品提供的基础色和语义色。校验以 `ThemeError::Geometry` 或 `ThemeError::Contrast` 报告不合格尺寸或颜色组合。所检查的正文、次要文字和 accent 前景组合要求至少 4.5:1，对焦点、边框和 accent 的特定表面组合要求至少 3:1。计算基于不透明 sRGB 颜色。`sift_theme` 和 `roam_theme` 只为 Gallery 提供参考值，不代表消费者批准的品牌色板。`theme_kit`、`kit` 和参考主题入口保持兼容。主题偏好支持 `Reference`、`Compact`、`Comfortable` 密度，以及增大文字、提高对比度和减少动态效果。显式设置可增强系统可访问性，不能关闭系统偏好。增大文字至少为基础字号的 125%。Rune Kit Core 负责最终文字缩放和触控下限。

`ThemePreferences::default()` 使用 `Reference` 密度，不请求增大文字、提高对比度或减少动态效果。`ThemeEnvironment::default()` 使用 1.0 倍文字大小，其他系统偏好均关闭。纯输入场景用 `themed_kit` 构造 Kit。窗口应用用 `view_theme_kit` 读取 `Cx` 系统设置，并在根视图设置窗口级动态效果策略。嵌套组件不覆盖此策略。Gallery 保留历史参考外观，并显示偏好和本地化交互场景。适配器的颜色检查不能替代实际像素、操作系统辅助技术或设备检查。偏好解析见 [`crates/contracts/tests/preferences.rs`](../crates/contracts/tests/preferences.rs)，主题映射见 [`crates/components/tests/theme_profiles.rs`](../crates/components/tests/theme_profiles.rs)。

## 上游源码依据

Rune 与 Rune Kit Core 的固定版本是 `080b6271e3f0d3e15b2d7c0a718265217a6a8084`。语言与方向复用 `crates/rune-i18n`、`crates/rune-text-types`、`crates/rune-el/src/el/direction.rs` 和 `crates/rune-kit-core/src/controls/text_input/input.rs`。性能记录由 Rune Host 处理，见 `crates/rune-host/src/frame/live_log.rs`。组件库不复制这些上游能力。

## 相关验收证据

- Gallery 交互、可访问树、方向与状态保留测试见 [`apps/gallery/src/main.rs`](../apps/gallery/src/main.rs)。
- 32 个本地化、32 个主题和 16 个 Notice CPU 场景及命令见[验收标准](acceptance-standard.md)。
- 固定消费者版本、源码对照和限制见[产品源码验证](../integration/README.md)。探针结果不代表实际产品接入。
