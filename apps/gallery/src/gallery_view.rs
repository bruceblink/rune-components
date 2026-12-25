use rune::{Cx, El, col, text};
use rune_component_contracts::{Density, EditMode, Intent, Locale, ProgressState};
use rune_kit_core::Button;

use crate::component_view::component_view;
use crate::model::{Consumer, Fixture, Variant, local};
use crate::notice::notice_gallery;
use crate::status_badge::badge_gallery;
use crate::theme::theme_spec;

pub(super) fn gallery_view(s: &Fixture, cx: &mut Cx<Fixture>) -> El {
    let k = rune_components::view_theme_kit(theme_spec(s).into(), s.preferences, cx)
        .expect("validated reference product theme");
    if s.badge_story {
        return col()
            .w_full()
            .padding(16.)
            .fill(k.c.page)
            .child(badge_gallery(s, &k))
            .lang(s.locale.tag());
    }
    if s.notice_story {
        return notice_story_view(s, &k);
    }
    if s.perf.is_some() || s.components_story {
        return components_story_view(s, &k);
    }
    interactive_story_view(s, &k)
}

fn notice_story_view(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    col()
        .w_full()
        .padding(16.)
        .fill(k.c.page)
        .child(notice_gallery(s, k))
        .lang(s.locale.tag())
}

fn components_story_view(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    col()
        .gap(16.)
        .padding(16.)
        .fill(k.c.page)
        .child(text(format!("{:?} / {:?}", s.consumer, s.intent)).color(k.c.text_base))
        .child(component_view(s, k))
        .lang(s.locale.tag())
}

fn interactive_story_view(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    let spacing = s.preferences.density.spacing();
    col()
        .h_full()
        .w_full()
        .scroll(rune::ScrollSpec::default())
        .gap(spacing.normal)
        .padding(spacing.normal)
        .fill(k.c.page)
        .lang(s.locale.tag())
        .child(
            text(format!(
                "Rune Components / {:?} / {:?}",
                s.consumer, s.variant
            ))
            .color(k.c.text_base),
        )
        .child(component_view(s, k))
        .child(
            text(local(
                s.locale,
                [
                    "Theme and accessibility",
                    "主题与无障碍",
                    "主題與無障礙",
                    "テーマとアクセシビリティ",
                ],
            ))
            .color(k.c.text_base),
        )
        .children(theme_controls(s, k))
        .children(product_controls(s, k))
        .children(wrapper_controls(s, k))
        .child(notice_gallery(s, k))
}

fn control(k: &rune_kit_core::Kit, key: &str, label: String, action: fn(&mut Fixture)) -> El {
    Button::new(label).on_press(action).build(k).key(key)
}

fn toggle(
    s: &Fixture,
    k: &rune_kit_core::Kit,
    key: &str,
    label: &str,
    on: bool,
    action: fn(&mut Fixture),
) -> El {
    let status = if on {
        local(s.locale, ["On", "开", "開", "オン"])
    } else {
        local(s.locale, ["Off", "关", "關", "オフ"])
    };
    Button::new(format!("{label}: {status}"))
        .pressed(on)
        .on_press(action)
        .build(k)
        .key(key)
}

fn theme_controls(s: &Fixture, k: &rune_kit_core::Kit) -> Vec<El> {
    let density = match s.preferences.density {
        Density::Reference => local(s.locale, ["Reference", "参考", "參考", "標準"]),
        Density::Compact => local(s.locale, ["Compact", "紧凑", "緊湊", "コンパクト"]),
        Density::Comfortable => local(s.locale, ["Comfortable", "宽松", "寬鬆", "ゆったり"]),
    };
    vec![
        control(
            k,
            "theme-density",
            format!(
                "{}: {density}",
                local(s.locale, ["Density", "密度", "密度", "密度"])
            ),
            cycle_density,
        ),
        toggle(
            s,
            k,
            "theme-text",
            local(
                s.locale,
                [
                    "Larger text (125%+)",
                    "放大文字（至少 125%）",
                    "放大文字（至少 125%）",
                    "文字拡大（125%以上）",
                ],
            ),
            s.preferences.larger_text,
            toggle_larger_text,
        ),
        toggle(
            s,
            k,
            "theme-contrast",
            local(
                s.locale,
                [
                    "Increase contrast",
                    "增强对比度",
                    "增強對比度",
                    "コントラストを上げる",
                ],
            ),
            s.preferences.increased_contrast,
            toggle_high_contrast,
        ),
        toggle(
            s,
            k,
            "theme-motion",
            local(
                s.locale,
                [
                    "Reduce motion",
                    "减少动态效果",
                    "減少動態效果",
                    "視差効果を減らす",
                ],
            ),
            s.preferences.reduced_motion,
            toggle_reduced_motion,
        ),
        control(
            k,
            "theme-language",
            format!(
                "{}: {}",
                local(s.locale, ["Language", "语言", "語言", "言語"]),
                s.locale.tag()
            ),
            cycle_locale,
        ),
        control(
            k,
            "theme-scheme",
            local(
                s.locale,
                [
                    "Switch light/dark",
                    "切换亮暗主题",
                    "切換亮暗主題",
                    "明暗テーマ切替",
                ],
            )
            .into(),
            toggle_theme,
        ),
    ]
}

fn product_controls(s: &Fixture, k: &rune_kit_core::Kit) -> Vec<El> {
    vec![
        control(
            k,
            "product",
            local(
                s.locale,
                ["Switch product", "切换产品", "切換產品", "製品切替"],
            )
            .into(),
            toggle_product,
        ),
        control(
            k,
            "implementation",
            local(
                s.locale,
                ["Switch implementation", "切换实现", "切換實作", "実装切替"],
            )
            .into(),
            cycle_implementation,
        ),
        control(
            k,
            "input-mode",
            local(
                s.locale,
                [
                    "Cycle input mode",
                    "切换输入模式",
                    "切換輸入模式",
                    "入力モード切替",
                ],
            )
            .into(),
            cycle_input_mode,
        ),
        control(
            k,
            "progress-state",
            local(
                s.locale,
                ["Cycle progress", "切换进度状态", "切換進度狀態", "進捗切替"],
            )
            .into(),
            cycle_progress,
        ),
        control(
            k,
            "reset-action",
            local(
                s.locale,
                ["Reset action", "重置操作", "重設操作", "操作リセット"],
            )
            .into(),
            reset_action,
        ),
        toggle(
            s,
            k,
            "enable-action",
            local(
                s.locale,
                ["Enable action", "启用操作", "啟用操作", "操作を有効にする"],
            ),
            s.enabled,
            toggle_action_enabled,
        ),
    ]
}

fn wrapper_controls(s: &Fixture, k: &rune_kit_core::Kit) -> Vec<El> {
    vec![
        control(
            k,
            "intent",
            local(
                s.locale,
                [
                    "Cycle button intent (wrapped)",
                    "切换按钮语义（封装）",
                    "切換按鈕語義（封裝）",
                    "ボタン用途切替（ラッパー）",
                ],
            )
            .into(),
            cycle_intent,
        ),
        control(
            k,
            "size",
            local(
                s.locale,
                [
                    "Cycle button size (wrapped)",
                    "切换按钮尺寸（封装）",
                    "切換按鈕尺寸（封裝）",
                    "ボタンサイズ切替（ラッパー）",
                ],
            )
            .into(),
            cycle_size,
        ),
        control(
            k,
            "toggle",
            local(
                s.locale,
                [
                    "Cycle toggle state (wrapped)",
                    "切换开关状态（封装）",
                    "切換開關狀態（封裝）",
                    "トグル状態切替（ラッパー）",
                ],
            )
            .into(),
            cycle_toggle_state,
        ),
        control(
            k,
            "width",
            local(
                s.locale,
                [
                    "Toggle input width (wrapped)",
                    "切换输入宽度（封装）",
                    "切換輸入寬度（封裝）",
                    "入力幅切替（ラッパー）",
                ],
            )
            .into(),
            toggle_input_width,
        ),
    ]
}

fn cycle_density(s: &mut Fixture) {
    s.preferences.density = match s.preferences.density {
        Density::Reference => Density::Compact,
        Density::Compact => Density::Comfortable,
        Density::Comfortable => Density::Reference,
    };
}

fn toggle_larger_text(s: &mut Fixture) {
    s.preferences.larger_text = !s.preferences.larger_text;
}

fn toggle_high_contrast(s: &mut Fixture) {
    s.preferences.increased_contrast = !s.preferences.increased_contrast;
}

fn toggle_reduced_motion(s: &mut Fixture) {
    s.preferences.reduced_motion = !s.preferences.reduced_motion;
}

fn cycle_locale(s: &mut Fixture) {
    s.locale = match s.locale {
        Locale::En => Locale::ZhHans,
        Locale::ZhHans => Locale::ZhHant,
        Locale::ZhHant => Locale::Ja,
        Locale::Ja => Locale::En,
    };
}

fn toggle_theme(s: &mut Fixture) {
    s.dark = !s.dark;
}

fn toggle_product(s: &mut Fixture) {
    s.consumer = match s.consumer {
        Consumer::Siftivra => Consumer::RoamSend,
        Consumer::RoamSend => Consumer::Siftivra,
    };
}

fn cycle_implementation(s: &mut Fixture) {
    s.variant = match s.variant {
        Variant::Raw => Variant::Kit,
        Variant::Kit => Variant::Wrapped,
        Variant::Wrapped => Variant::Raw,
    };
}

fn cycle_input_mode(s: &mut Fixture) {
    s.mode = match s.mode {
        EditMode::Editable => EditMode::ReadOnly,
        EditMode::ReadOnly => EditMode::Disabled,
        EditMode::Disabled => EditMode::Editable,
    };
}

fn cycle_progress(s: &mut Fixture) {
    s.progress = match s.progress {
        ProgressState::Measured { .. } if s.progress.is_fully_measured() => ProgressState::Verified,
        ProgressState::Unknown => ProgressState::Measured {
            done: 0,
            total: 100,
        },
        ProgressState::Measured { done: 0, total } => ProgressState::Measured {
            done: total / 2 + total % 2,
            total,
        },
        ProgressState::Measured { total, .. } => ProgressState::Measured { done: total, total },
        ProgressState::Verified => ProgressState::Unknown,
    };
}

fn reset_action(s: &mut Fixture) {
    s.busy = false;
    s.presses = 0;
}

fn toggle_action_enabled(s: &mut Fixture) {
    s.enabled = !s.enabled;
}

fn cycle_intent(s: &mut Fixture) {
    s.intent = match s.intent {
        Intent::Primary => Intent::Secondary,
        Intent::Secondary => Intent::Destructive,
        Intent::Destructive => Intent::Primary,
    };
}

fn cycle_size(s: &mut Fixture) {
    use rune_components::ControlSize::*;
    s.button_size = match s.button_size {
        Mini => Small,
        Small => Regular,
        Regular => Large,
        Large => ExtraLarge,
        _ => Mini,
    };
}

fn cycle_toggle_state(s: &mut Fixture) {
    s.toggled = match s.toggled {
        None => Some(false),
        Some(false) => Some(true),
        Some(true) => None,
    };
}

fn toggle_input_width(s: &mut Fixture) {
    use rune_components::InputWidth::*;
    s.input_width = match s.input_width {
        KitDefault => Fill,
        Fill => KitDefault,
    };
}
