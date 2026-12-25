//! Compact, non-interactive status feedback built on Rune Kit Core Badge.
//! The host owns the actual status and localized label. Persistent or urgent
//! messages needing an announcement belong in Notice, not repeated badges.
use rune::El;
use rune_component_contracts::notice::validate_notice;
use rune_component_contracts::{Locale, NoticeError, NoticeTone};
use rune_kit_core::{Badge, BadgeVariant, Kit};

/// A static status label. Unlike an actionable tag, it has no input handler,
/// focus target, live announcement, or automatic domain-state interpretation.
pub fn status_badge(
    key: &str,
    label: &str,
    tone: NoticeTone,
    kit: &Kit,
) -> Result<El, NoticeError> {
    status_badge_with_locale(key, label, tone, Locale::En, kit)
}

/// Render an already-localized status label that can wrap in a narrow layout.
/// Severity only affects the upstream palette; visible text remains complete.
pub fn status_badge_with_locale(
    key: &str,
    label: &str,
    tone: NoticeTone,
    locale: Locale,
    kit: &Kit,
) -> Result<El, NoticeError> {
    validate_notice(key, label)?;
    let variant = match tone {
        NoticeTone::Info | NoticeTone::Offline => BadgeVariant::Neutral,
        NoticeTone::Success => BadgeVariant::Success,
        NoticeTone::Warning => BadgeVariant::Warning,
        NoticeTone::Error => BadgeVariant::Danger,
    };
    Ok(Badge::new(label)
        .variant(variant)
        .role(Some("note"))
        .a11y_label(label)
        .a11y_children(false)
        .wrap_anywhere()
        .build(kit)
        .key(key)
        .lang(locale.tag()))
}
