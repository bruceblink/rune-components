use rune::{Color, Cx, El, col, el, text, text_input};
use rune_component_contracts::{ButtonState, EditMode, InputState, Locale, ProgressState};
use rune_kit_core::{Button, ButtonVariant, Progress, TextInput};

use crate::model::{Consumer, Fixture, Variant, activate, edit, labels};
use crate::theme::theme_spec;

pub(super) fn view(s: &Fixture, cx: &mut Cx<Fixture>) -> El {
    let k = rune_components::view_theme_kit(theme_spec(s).into(), s.preferences, cx)
        .expect("validated reference product theme");
    component_view(s, &k)
}
pub(super) fn component_view(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    let roam = matches!(s.consumer, Consumer::RoamSend);
    let spec = theme_spec(s);
    let semantic = spec.semantics();
    let (action, field, progress_label, description) = labels(s.locale, roam);
    let state = ButtonState {
        enabled: s.enabled,
        busy: s.busy,
        toggled: s.toggled,
    };
    let input = InputState {
        mode: s.mode,
        invalid: roam,
        required: roam,
    };
    let fraction = s.progress.fraction().expect("fixture validated");
    let value = if s.locale == Locale::En && !matches!(s.variant, Variant::Wrapped) {
        match s.progress {
            ProgressState::Measured { done, total } => format!("{done} / {total}"),
            _ => s.progress.value_text().unwrap(),
        }
    } else {
        s.progress.value_text_for(s.locale).unwrap()
    };
    let input_view = ComponentInput {
        action,
        field,
        progress_label,
        description,
        state,
        input,
        fraction,
        value,
        roam,
    };
    let (b, i, p) = match s.variant {
        Variant::Raw => raw_controls(s, spec, semantic, input_view),
        Variant::Kit => kit_controls(s, k, input_view),
        Variant::Wrapped => wrapped_controls(s, k, input_view),
    };
    let color = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b);
    let group = col();
    let group = if s.input_width == rune_components::InputWidth::Fill
        && matches!(s.variant, Variant::Wrapped)
    {
        group.w_full()
    } else {
        group.w(280.)
    };
    group
        .gap(s.preferences.density.spacing().normal)
        .fill(color(spec.canvas))
        .child(b)
        .child(i)
        .child(p)
}

struct ComponentInput {
    action: &'static str,
    field: &'static str,
    progress_label: &'static str,
    description: &'static str,
    state: ButtonState,
    input: InputState,
    fraction: Option<f32>,
    value: String,
    roam: bool,
}

fn raw_controls(
    s: &Fixture,
    spec: rune_components::ThemeSpec,
    semantic: rune_component_contracts::SemanticPalette,
    data: ComponentInput,
) -> (El, El, El) {
    let color = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b);
    let button = el()
        .key("action")
        .role("button")
        .label(data.action)
        .disabled(!data.state.accepts_activation())
        .focusable(data.state.accepts_activation())
        .busy(s.busy)
        .size(180., 44.)
        .radius(spec.control_radius)
        .fill(color(semantic.surface))
        .center()
        .child(text(data.action).color(color(semantic.text)))
        .on_press(activate);
    let input = text_input(&s.edit, rune::tok::TextStyle::new(14., 400.))
        .key("field")
        .label(data.field)
        .single_line()
        .focusable(data.input.focusable())
        .disabled(s.mode == EditMode::Disabled)
        .read_only(s.mode == EditMode::ReadOnly)
        .invalid(data.input.invalid)
        .required(data.input.required)
        .on_edit(edit)
        .size(280., 32.);
    let mut progress = col()
        .key("progress")
        .role("progressbar")
        .label(data.progress_label)
        .a11y_value(data.value.clone())
        .child(text(data.value.clone()).color(color(semantic.text)));
    if let Some(fraction) = data.fraction {
        progress = progress
            .range_value(fraction as f64, 0., 1.)
            .child(el().w(180. * fraction).h(6.).fill(color(spec.accent)));
    }
    (button, input, progress)
}

fn kit_controls(s: &Fixture, k: &rune_kit_core::Kit, data: ComponentInput) -> (El, El, El) {
    (
        Button::new(data.action)
            .variant(if s.busy {
                ButtonVariant::Loading
            } else {
                ButtonVariant::Neutral
            })
            .disabled(!data.state.accepts_activation())
            .on_press(activate)
            .build(k)
            .key("action"),
        TextInput::new(&s.edit)
            .label(data.field)
            .required(data.input.required)
            .invalid(data.input.invalid)
            .disabled(s.mode == EditMode::Disabled)
            .read_only(s.mode == EditMode::ReadOnly)
            .on_edit(edit)
            .build(k)
            .key("field"),
        Progress::new(data.fraction)
            .label(data.progress_label)
            .value_text(data.value)
            .show_value()
            .build(k)
            .key("progress"),
    )
}

fn wrapped_controls(s: &Fixture, k: &rune_kit_core::Kit, data: ComponentInput) -> (El, El, El) {
    (
        rune_components::button_with_presentation(
            "action",
            data.action,
            data.state,
            rune_components::ButtonPresentation {
                intent: s.intent,
                size: s.button_size,
                help: None,
            },
            k,
            activate,
        ),
        rune_components::input_with_config(
            "field",
            data.field,
            &s.edit,
            data.input,
            rune_components::InputConfig {
                presentation: rune_components::InputPresentation {
                    options: rune_components::InputOptions {
                        placeholder: data.field,
                        description: data.roam.then_some(data.description),
                    },
                    direction: Some(if data.roam {
                        rune::Direction::Ltr
                    } else {
                        rune::Direction::Auto
                    }),
                    language: Some(s.locale),
                },
                width: s.input_width,
            },
            k,
            edit,
        ),
        rune_components::progress_with_locale(
            "progress",
            data.progress_label,
            s.progress,
            s.locale,
            k,
        )
        .unwrap(),
    )
}
