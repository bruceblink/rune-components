//! Validated, localized progress presentation.
use rune::El;
pub use rune_component_contracts::{Locale, ProgressError, ProgressMessage, ProgressState};
use rune_kit_core::{Kit, Progress};

/// Progress semantic text is derived from state, rather than supplied by the caller.
pub fn progress(
    key: &str,
    label: &str,
    state: ProgressState,
    kit: &Kit,
) -> Result<El, ProgressError> {
    progress_with_locale(key, label, state, Locale::En, kit)
}
/// Render a localized label and validated state-derived value. The application owns label translation.
pub fn progress_with_locale(
    key: &str,
    label: &str,
    state: ProgressState,
    locale: Locale,
    kit: &Kit,
) -> Result<El, ProgressError> {
    let value = state.fraction()?;
    Ok(Progress::new(value)
        .label(label)
        .value_text(state.value_text_for(locale)?)
        .show_value()
        .color(if state.is_verified() {
            kit.c.success.fg
        } else {
            kit.c.border_active
        })
        .essential(false)
        .build(kit)
        .key(key)
        .lang(locale.tag()))
}
