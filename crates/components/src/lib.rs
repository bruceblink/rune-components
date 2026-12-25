//! Public UI facade. Host owns state and authorization; Rune owns editing and focus.
//! The module paths and the original root-level API are both supported.
pub mod button;
pub mod notice;
pub mod progress;
pub mod status_badge;
pub mod text_input;
pub mod theme;

pub use button::{
    ButtonPresentation, ControlSize, button, button_with_intent, button_with_presentation,
};
pub use notice::{notice, notice_with_locale};
pub use progress::{progress, progress_with_locale};
pub use rune_component_contracts::{
    ButtonState, EditMode, InputState, Intent, Locale, NoticeAnnouncement, NoticeError,
    NoticeState, NoticeTone, ProgressError, ProgressMessage, ProgressState, SemanticPalette,
    SemanticTheme, ThemeError, ThemeSpec,
};
pub use status_badge::{status_badge, status_badge_with_locale};
pub use text_input::{
    InputConfig, InputOptions, InputPresentation, InputWidth, input, input_with_config,
    input_with_options, input_with_presentation,
};
pub use theme::{
    Density, EffectivePreferences, Spacing, ThemeEnvironment, ThemePreferences, kit, theme_kit,
    themed_kit, view_theme_kit,
};
