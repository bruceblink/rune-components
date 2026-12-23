// Import the product theme tokens as source; the app state and icon are synthetic.
#[allow(dead_code)]
#[path = "../../../../source/siftivra/apps/desktop/src/design_system.rs"]
mod design_system;

use design_system::{Appearance, ThemeTokens};
use rune::rune_a11y::Toggled;
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_core::{IconButton, Kit, PaletteSeed, over};

static SYNTHETIC_ICON: rune::Icon = rune::Icon::svg(
    "g42-theme-toggle",
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"8\"/></svg>",
);

#[derive(Clone, Copy)]
struct AppState {
    appearance: Appearance,
    activations: u8,
    toggled: bool,
}

fn kit(theme: ThemeTokens) -> Kit {
    Kit::from_palette(PaletteSeed {
        bg: theme.canvas,
        fg: theme.text,
        accent: theme.accent,
    })
}

fn toggle(s: &mut AppState) {
    s.appearance = s.appearance.toggled();
    s.activations += 1;
}

fn toggle_pressed(s: &mut AppState) {
    s.toggled = !s.toggled;
}

fn view(s: &AppState, _: &mut Cx<AppState>) -> El {
    let theme = ThemeTokens::for_mode(s.appearance);
    let label = s.appearance.toggle_label();
    let theme_button = IconButton::new(&SYNTHETIC_ICON)
        .size_px(36.0, 36.0)
        .label(label)
        .help(label)
        .press_on_return(true)
        .on_press(toggle)
        .build(&kit(theme))
        .key("theme-toggle")
        .tab_always(true);
    let pressed_probe = IconButton::new(&SYNTHETIC_ICON)
        .size_px(36.0, 36.0)
        .label("ARIA toggle probe")
        .help("Toggle the synthetic pressed state")
        .pressed(s.toggled)
        .on_press(toggle_pressed)
        .build(&kit(theme))
        .key("aria-toggle-probe");
    col().gap(8.0).child(theme_button).child(pressed_probe)
}

#[test]
fn icon_button_supports_a_dynamic_theme_command_and_keyboard_focus() {
    let mut rt = Runtime::new(
        AppState {
            appearance: Appearance::Dark,
            activations: 0,
            toggled: false,
        },
        view,
        (120.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let tree = rt.accessibility_tree();
    let button = tree
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Switch to light theme"))
        .map(|(_, node)| node)
        .unwrap();
    assert_eq!(button.label(), Some("Switch to light theme"));
    assert_eq!(button.description(), Some("Switch to light theme"));
    assert!(!button.is_disabled());
    assert!(!button.is_busy());
    assert_eq!(
        button.toggled(),
        None,
        "a theme command does not advertise aria-pressed"
    );
    let toggle_node = tree
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("ARIA toggle probe"))
        .map(|(_, node)| node)
        .unwrap();
    assert_eq!(toggle_node.toggled(), Some(Toggled::False));

    rt.key(KeyEvent {
        key: Key::Tab,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.presented_focus_key(),
        Some("theme-toggle"),
        "El::tab_always keeps the control in the keyboard focus order"
    );
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    rt.frame(2.0 / 60.0);
    assert_eq!(rt.state.activations, 1);
    assert_eq!(rt.state.appearance, Appearance::Light);
    let tree = rt.accessibility_tree();
    let button = tree
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Switch to dark theme"))
        .map(|(_, node)| node)
        .unwrap();
    assert_eq!(button.label(), Some("Switch to dark theme"));
    assert_eq!(button.description(), Some("Switch to dark theme"));
    assert_eq!(button.toggled(), None);

    let (x, y) = rt.find("aria-toggle-probe").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(2.5 / 60.0);
    assert!(rt.state.toggled);
    let tree = rt.accessibility_tree();
    let toggle_node = tree
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("ARIA toggle probe"))
        .map(|(_, node)| node)
        .unwrap();
    assert_eq!(toggle_node.toggled(), Some(Toggled::True));

    let (x, y) = rt.find("theme-toggle").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(3.0 / 60.0);
    assert_eq!(rt.state.activations, 2);
    assert_eq!(rt.state.appearance, Appearance::Dark);
}

fn contrast_ratio(a: rune::Color, b: rune::Color) -> f32 {
    let a_luminance = a.luminance();
    let b_luminance = b.luminance();
    let (lighter, darker) = if a_luminance >= b_luminance {
        (a_luminance, b_luminance)
    } else {
        (b_luminance, a_luminance)
    };
    (lighter + 0.05) / (darker + 0.05)
}

#[test]
fn theme_toggle_separator_reports_composited_contrast() {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let theme = ThemeTokens::for_mode(appearance);
        let visible_surface = over(theme.surface, theme.sidebar);
        let border_on_surface = over(theme.separator, visible_surface);
        let border_on_sidebar = over(theme.separator, theme.sidebar);
        let surface_ratio = contrast_ratio(border_on_surface, visible_surface);
        let sidebar_ratio = contrast_ratio(border_on_sidebar, theme.sidebar);
        let text_ratio = contrast_ratio(theme.text, theme.surface);
        let selected_ratio = contrast_ratio(theme.accent_text, theme.accent);
        let pressed_ratio = contrast_ratio(theme.accent_text, theme.accent);

        assert_eq!(theme.separator.a >= 0.999, appearance == Appearance::Dark);
        assert!(
            text_ratio >= 4.5,
            "{appearance:?} ordinary text on surface: {text_ratio:.2}:1"
        );
        assert!(
            selected_ratio >= 4.5,
            "{appearance:?} selected on-accent text: {selected_ratio:.2}:1"
        );
        assert!(
            pressed_ratio >= 4.5,
            "{appearance:?} pressed on-accent text: {pressed_ratio:.2}:1"
        );
        println!(
            "Siftivra {:?}: text/surface={:.2}:1, selected and pressed on-accent/accent={:.2}:1; separator alpha={:.3}; border contrast on surface={:.2}:1 ({} 3:1), on sidebar={:.2}:1 ({} 3:1)",
            appearance,
            text_ratio,
            selected_ratio,
            theme.separator.a,
            surface_ratio,
            if surface_ratio >= 3.0 {
                "meets"
            } else {
                "below"
            },
            sidebar_ratio,
            if sidebar_ratio >= 3.0 {
                "meets"
            } else {
                "below"
            },
        );
    }
}
