# G2.2 原生专项公共 API 与国际化增量
- 保持 Button、InputOptions、input_with_options、progress、value_text 的原有调用形式。扩充 InputPresentation 与 input_with_presentation，用于可选语言元数据与 Rune Direction；不替代 Rune 原生编辑器。
- Locale 四种固定参考语言 en、zh-Hans、zh-Hant、ja；精确标签（大小写不敏感），不负责 CLDR/完整 BCP47 协商。产品使用 Rune rune-i18n 协商和注入标签。Gallery 演示标签已本地化，导航及完整产品翻译不在范围内。
- ProgressMessage 将状态语义和字符串分开。value_text_for / progress_with_locale 注入本地化语义，旧入口保持英文。保持 full 与 verified 区分。数字计数采用 ASCII 参考形式；真实 locale 数字格式留给产品或后续公共格式器。ProgressError/ThemeError 实现标准错误接口。
- 上游核查：crates/rune-i18n/src/lib.rs、locale.rs；crates/rune-text-types/src/direction.rs；crates/rune-el/src/el/direction.rs；Rune Kit Core TextInput.dir；crates/rune-host/src/frame/live_log.rs。使用上游已有能力，避免重复实现编辑、输入法、语言协商和性能记录。
- 方向 Auto/Ltr/Rtl 及混合 Arabic/组合字符/emoji 输入属于编辑契约；不表示完整 RTL 界面、屏幕阅读器或系统 IME 已验收。
