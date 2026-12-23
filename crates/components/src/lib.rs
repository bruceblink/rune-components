//! Candidate public UI facade. Host owns state and authorization; Rune owns editing and focus.
use rune::{Color, Direction, El, TextEdit, TextStyle};
pub use rune_component_contracts::{
    ButtonState, EditMode, InputState, Intent, Locale, ProgressError, ProgressMessage,
    ProgressState, SemanticTheme, ThemeError, ThemeSpec,
};
use rune_kit_core::{
    Button, ButtonMetrics, ButtonVariant, FieldMetrics, FocusRingMetrics, Kit, PaletteSeed,
    Progress, ProgressMetrics, TextInput,
};

pub fn theme_kit(theme: SemanticTheme) -> Result<Kit, ThemeError> {
    theme.validate()?;
    let spec = theme.base;
    let t = theme.palette;
    let color = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b);
    let mut k = Kit::from_palette(PaletteSeed {
        bg: color(spec.canvas),
        fg: color(t.text),
        accent: color(spec.accent),
    });
    k.c.page = color(spec.canvas);
    k.c.bg_base = color(spec.canvas);
    k.c.layer_01 = color(t.surface);
    k.c.bg_button_neutral = color(t.surface);
    k.c.surface_base = color(t.surface);
    k.c.bg_accent = color(spec.accent);
    k.c.bg_icon_button_contrast = color(spec.accent);
    k.c.submit_fg = color(t.on_accent);
    k.c.submit_icon = color(t.on_accent);
    k.c.text_base = color(t.text);
    k.c.std_text = color(t.text);
    k.c.text_strong = color(t.text);
    k.c.text_muted = color(t.muted);
    k.c.text_weak = color(t.muted);
    k.c.icon_base = color(t.text);
    k.c.icon_muted = color(t.muted);
    k.c.border_base = color(t.border);
    k.c.border_weak = color(t.border);
    k.c.border_focus = color(t.focus);
    k.c.border_active = color(spec.accent);
    for (state, rgb) in [
        (&mut k.c.success, t.success),
        (&mut k.c.warning, t.warning),
        (&mut k.c.danger, t.danger),
    ] {
        state.fg = color(rgb);
        state.icon = color(rgb);
        state.border = color(rgb);
    }
    k.radius.md = spec.control_radius;
    k.ty.ui = TextStyle::new(theme.text_size, 400.).lh(theme.text_size * 1.5);
    k.ty.ui_medium = TextStyle::new(theme.text_size, 500.).lh(theme.text_size * 1.5);
    k.ty.ui_compact = k.ty.ui;
    k.ty.text_small = k.ty.ui;
    k.ty.text_small_medium = k.ty.ui_medium;
    let mut sizes = ButtonMetrics::kit(&k);
    sizes.regular.height = spec.button_height;
    sizes.regular.radius = spec.control_radius;
    k.metrics.button = Some(sizes);
    k.metrics.field = Some(FieldMetrics {
        height: theme.field_height,
        large_height: theme.field_height,
        radius: spec.control_radius,
        focus_width: theme.focus_width,
        focus_offset: -theme.focus_width,
        ..FieldMetrics::kit(&k)
    });
    k.metrics.focus_ring = Some(FocusRingMetrics {
        width: theme.focus_width,
        offset: 2.,
    });
    k.metrics.progress = Some(ProgressMetrics {
        height: theme.progress_height,
        ..ProgressMetrics::kit(&k)
    });
    Ok(k)
}
/// Convenience for reference Gallery fixtures. Applications should pass their full validated theme.
pub fn kit(spec: ThemeSpec) -> Kit {
    theme_kit(spec.into()).expect("reference theme must be valid")
}

/// Secondary is the default intent. Callback must recheck domain state; this is not authorization.
pub fn button<M: 'static>(
    key: &str,
    label: &str,
    state: ButtonState,
    kit: &Kit,
    on_press: impl Fn(&mut M) + 'static,
) -> El {
    button_with_intent(key, label, Intent::Secondary, state, kit, on_press)
}
/// Intent sets visual emphasis; busy and disabled override activation, not domain authorization.
pub fn button_with_intent<M: 'static>(
    key: &str,
    label: &str,
    intent: Intent,
    state: ButtonState,
    kit: &Kit,
    on_press: impl Fn(&mut M) + 'static,
) -> El {
    let variant = if state.busy {
        ButtonVariant::Loading
    } else {
        match intent {
            Intent::Primary => ButtonVariant::Submit,
            Intent::Secondary => ButtonVariant::Neutral,
            Intent::Destructive => ButtonVariant::Danger,
        }
    };
    let mut b = Button::new(label).variant(variant);
    if let Some(on) = state.toggled {
        b = b.pressed(on);
    }
    b.disabled(!state.accepts_activation())
        .on_press(on_press)
        .build(kit)
        .key(key)
        .busy(state.busy)
}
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
    let options = presentation.options;
    let mut field = TextInput::new(edit)
        .label(label)
        .placeholder(options.placeholder)
        .required(state.required)
        .invalid(state.invalid)
        .disabled(state.mode == EditMode::Disabled)
        .read_only(state.mode == EditMode::ReadOnly);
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
