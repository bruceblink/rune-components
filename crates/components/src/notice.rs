//! Persistent status feedback built on Rune Kit Core Callout, not a new renderer.
use rune::El;
use rune_component_contracts::notice::validate_notice;
pub use rune_component_contracts::{
    Locale, NoticeAnnouncement, NoticeError, NoticeState, NoticeTone,
};
use rune_kit_core::{Callout, CalloutVariant, Kit};

/// Render a persistent notice. The host supplies a meaningful visible message,
/// stable key and explicit announcement policy. No timers or domain transitions.
pub fn notice(key: &str, message: &str, state: NoticeState, kit: &Kit) -> Result<El, NoticeError> {
    notice_with_locale(key, message, state, Locale::En, kit)
}

/// As above, with reference language metadata. The message is already localized
/// by the host; this function does not translate or infer severity from text.
pub fn notice_with_locale(
    key: &str,
    message: &str,
    state: NoticeState,
    locale: Locale,
    kit: &Kit,
) -> Result<El, NoticeError> {
    validate_notice(key, message)?;
    let variant = match state.tone {
        NoticeTone::Info => CalloutVariant::Info,
        NoticeTone::Success => CalloutVariant::Success,
        NoticeTone::Warning => CalloutVariant::Warning,
        NoticeTone::Error => CalloutVariant::Danger,
        // Neither consumer has an approved dedicated offline callout palette.
        // Use neutral styling and require a meaningful visible message.
        NoticeTone::Offline => CalloutVariant::Neutral,
    };
    let role = match state.announcement {
        NoticeAnnouncement::Static => "note",
        NoticeAnnouncement::Polite => "status",
        NoticeAnnouncement::Assertive => "alert",
    };
    Ok(Callout::new()
        .variant(variant)
        .role(role)
        .description(message)
        .label(message)
        .wrap_anywhere()
        .build(kit)
        .key(key)
        .lang(locale.tag()))
}
