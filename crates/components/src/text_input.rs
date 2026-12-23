//! Single-line editor facade; Rune owns editing and focus.
use rune::{Direction, El, TextEdit};
pub use rune_component_contracts::{EditMode, InputState, Locale};
use rune_kit_core::{Kit, TextInput};

/// Accessible name plus optional placeholder and description. The latter is not a visible error label.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputOptions<'a> {
    pub placeholder: &'a str,
    pub description: Option<&'a str>,
}
pub fn input<M: 'static>(
    key: &str,
    label: &str,
    edit: &TextEdit,
    state: InputState,
    kit: &Kit,
    lens: impl Fn(&mut M) -> &mut TextEdit + 'static,
) -> El {
    input_with_options(key, label, edit, state, InputOptions::default(), kit, lens)
}
pub fn input_with_options<M: 'static>(
    key: &str,
    label: &str,
    edit: &TextEdit,
    state: InputState,
    options: InputOptions<'_>,
    kit: &Kit,
    lens: impl Fn(&mut M) -> &mut TextEdit + 'static,
) -> El {
    input_with_presentation(
        key,
        label,
        edit,
        state,
        InputPresentation {
            options,
            ..Default::default()
        },
        kit,
        lens,
    )
}
/// Optional direction and language metadata; defaults preserve inherited Rune layout direction.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputPresentation<'a> {
    pub options: InputOptions<'a>,
    pub direction: Option<Direction>,
    pub language: Option<Locale>,
}
pub fn input_with_presentation<M: 'static>(
    key: &str,
    label: &str,
    edit: &TextEdit,
    state: InputState,
    presentation: InputPresentation<'_>,
    kit: &Kit,
    lens: impl Fn(&mut M) -> &mut TextEdit + 'static,
) -> El {
    input_with_config(
        key,
        label,
        edit,
        state,
        InputConfig {
            presentation,
            ..Default::default()
        },
        kit,
        lens,
    )
}

/// Keep upstream kit width policy or explicitly fill the parent. No custom layout engine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputWidth {
    #[default]
    KitDefault,
    Fill,
}

/// Extended input presentation; existing public structs remain source-compatible.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputConfig<'a> {
    pub presentation: InputPresentation<'a>,
    pub width: InputWidth,
}

pub fn input_with_config<M: 'static>(
    key: &str,
    label: &str,
    edit: &TextEdit,
    state: InputState,
    config: InputConfig<'_>,
    kit: &Kit,
    lens: impl Fn(&mut M) -> &mut TextEdit + 'static,
) -> El {
    let presentation = config.presentation;
    let options = presentation.options;
    let mut field = TextInput::new(edit)
        .label(label)
        .placeholder(options.placeholder)
        .required(state.required)
        .invalid(state.invalid)
        .disabled(state.mode == EditMode::Disabled)
        .read_only(state.mode == EditMode::ReadOnly);
    if config.width == InputWidth::Fill {
        field = field.width(None);
    }
    if let Some(description) = options.description {
        field = field.description(description);
    }
    if let Some(direction) = presentation.direction {
        field = field.dir(direction);
    }
    let el = field.on_edit(lens).build(kit).key(key);
    if let Some(language) = presentation.language {
        el.lang(language.tag())
    } else {
        el
    }
}
