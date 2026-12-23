//! Button presentation; activation and state ownership remain with the host.
use rune::El;
pub use rune_component_contracts::{ButtonState, Intent};
pub use rune_kit_core::ControlSize;
use rune_kit_core::{Button, ButtonVariant, Kit};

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
/// Presentation only: no business permissions, keyboard policy or state ownership.
/// The default uses the same regular size and secondary intent as the original API.
#[derive(Clone, Copy, Debug)]
pub struct ButtonPresentation<'a> {
    pub intent: Intent,
    pub size: ControlSize,
    pub help: Option<&'a str>,
}
impl Default for ButtonPresentation<'_> {
    fn default() -> Self {
        Self {
            intent: Intent::Secondary,
            size: ControlSize::Regular,
            help: None,
        }
    }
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
    button_with_presentation(
        key,
        label,
        state,
        ButtonPresentation {
            intent,
            ..Default::default()
        },
        kit,
        on_press,
    )
}

/// Size and help delegate to Rune Kit Core. Busy or disabled always blocks activation.
pub fn button_with_presentation<M: 'static>(
    key: &str,
    label: &str,
    state: ButtonState,
    presentation: ButtonPresentation<'_>,
    kit: &Kit,
    on_press: impl Fn(&mut M) + 'static,
) -> El {
    let variant = if state.busy {
        ButtonVariant::Loading
    } else {
        match presentation.intent {
            Intent::Primary => ButtonVariant::Submit,
            Intent::Secondary => ButtonVariant::Neutral,
            Intent::Destructive => ButtonVariant::Danger,
        }
    };
    let mut b = Button::new(label)
        .variant(variant)
        .control_size(presentation.size);
    if let Some(help) = presentation.help {
        b = b.help(help);
    }
    if let Some(on) = state.toggled {
        b = b.pressed(on);
    }
    b.disabled(!state.accepts_activation())
        .on_press(on_press)
        .build(kit)
        .key(key)
        .busy(state.busy)
}
