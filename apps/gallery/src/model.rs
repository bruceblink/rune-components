use crate::runtime::NativeWorkload;
use rune::TextEdit;
use rune_component_contracts::{EditMode, Intent, Locale, ProgressState, ThemePreferences};

pub(super) const INPUT_SAMPLE_TEXT: &str = "synthetic sample (not a ticket)";

#[derive(Clone, Copy, Debug)]
pub(super) enum Variant {
    Raw,
    Kit,
    Wrapped,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Consumer {
    Siftivra,
    RoamSend,
}
pub(super) struct Fixture {
    pub(super) consumer: Consumer,
    pub(super) variant: Variant,
    pub(super) dark: bool,
    pub(super) mode: EditMode,
    pub(super) enabled: bool,
    pub(super) busy: bool,
    pub(super) presses: u32,
    pub(super) edit: TextEdit,
    pub(super) progress: ProgressState,
    pub(super) intent: Intent,
    pub(super) button_size: rune_components::ControlSize,
    pub(super) input_width: rune_components::InputWidth,
    pub(super) toggled: Option<bool>,
    pub(super) locale: Locale,
    pub(super) perf: Option<NativeWorkload>,
    pub(super) preferences: ThemePreferences,
    pub(super) components_story: bool,
    pub(super) notice_story: bool,
    pub(super) badge_story: bool,
}
impl Fixture {
    pub(super) fn new(
        consumer: Consumer,
        variant: Variant,
        dark: bool,
        mode: EditMode,
        progress: ProgressState,
    ) -> Self {
        Self {
            consumer,
            variant,
            dark,
            mode,
            progress,
            enabled: true,
            busy: false,
            presses: 0,
            edit: TextEdit::default(),
            intent: Intent::Secondary,
            button_size: rune_components::ControlSize::Regular,
            input_width: rune_components::InputWidth::KitDefault,
            toggled: None,
            locale: Locale::En,
            perf: None,
            preferences: ThemePreferences::default(),
            components_story: false,
            notice_story: false,
            badge_story: false,
        }
    }
}
pub(super) fn activate(s: &mut Fixture) {
    if s.enabled && !s.busy {
        s.presses += 1;
        s.busy = true;
    }
}
pub(super) fn edit(s: &mut Fixture) -> &mut TextEdit {
    &mut s.edit
}
pub(super) fn labels(
    locale: Locale,
    roam: bool,
) -> (&'static str, &'static str, &'static str, &'static str) {
    match (locale, roam) {
        (Locale::En, false) => ("Refresh", "Search", "Progress", "Search"),
        (Locale::En, true) => (
            "Receive",
            "Ticket",
            "Progress",
            "Enter a valid transfer ticket",
        ),
        (Locale::ZhHans, false) => ("刷新", "搜索", "进度", "搜索"),
        (Locale::ZhHans, true) => ("接收", "传输票据", "进度", "请输入有效的传输票据"),
        (Locale::ZhHant, false) => ("重新整理", "搜尋", "進度", "搜尋"),
        (Locale::ZhHant, true) => ("接收", "傳輸票據", "進度", "請輸入有效的傳輸票據"),
        (Locale::Ja, false) => ("更新", "検索", "進捗", "検索"),
        (Locale::Ja, true) => (
            "受信",
            "転送チケット",
            "進捗",
            "有効な転送チケットを入力してください",
        ),
    }
}

// Gallery chrome is localized independently of the library's progress catalog.
pub(super) fn local(locale: Locale, values: [&'static str; 4]) -> &'static str {
    values[match locale {
        Locale::En => 0,
        Locale::ZhHans => 1,
        Locale::ZhHant => 2,
        Locale::Ja => 3,
    }]
}
