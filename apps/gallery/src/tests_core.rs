use crate::component_view::view;
use crate::gallery_view::gallery_view;
use crate::model::{Consumer, Fixture, INPUT_SAMPLE_TEXT, Variant, activate, edit};
use crate::scenarios::suite;
use rune::rune_a11y::Role;
use rune::{Cx, El, Env, Ime, Runtime, col};
use rune_component_contracts::{
    ButtonState, Density, EditMode, InputState, Intent, Locale, ProgressState, sift_theme,
};

#[test]
fn three_way_gallery() {
    suite();
}

#[test]
fn wrapper_rejects_invalid_progress_before_render() {
    let k = rune_components::kit(sift_theme(true));
    for p in [
        ProgressState::Measured { done: 0, total: 0 },
        ProgressState::Measured { done: 2, total: 1 },
    ] {
        assert!(rune_components::progress("p", "Progress", p, &k).is_err());
    }
}
#[test]
fn keyboard_activation_and_readonly_focus() {
    use rune::{Key, KeyEvent, Mods};
    for variant in [Variant::Raw, Variant::Kit, Variant::Wrapped] {
        let mut rt = Runtime::new(
            Fixture::new(
                Consumer::RoamSend,
                variant,
                true,
                EditMode::ReadOnly,
                ProgressState::Unknown,
            ),
            view,
            (390., 240.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("action", true));
        rt.frame(0.016);
        rt.key(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.key_up(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.032);
        assert_eq!(rt.state.presses, 1);
        rt.key(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.key_up(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.048);
        assert_eq!(rt.state.presses, 1);
        rt.update(|_, tx| tx.focus("field", true));
        rt.frame(0.064);
        let t = rt.accessibility_tree();
        let focused = t.nodes.iter().find(|(id, _)| *id == t.focus).unwrap();
        assert_eq!(focused.1.role(), Role::TextInput);
        assert!(focused.1.is_read_only());
        println!(
            "keyboard={variant:?} presses={} focus={:?}",
            rt.state.presses,
            focused.1.role()
        );
    }
}

#[test]
fn wrapped_input_modes_keep_seeded_text_and_accessibility_actions() {
    use rune::rune_a11y::Action;

    for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
        let mut state = Fixture::new(
            Consumer::RoamSend,
            Variant::Wrapped,
            true,
            mode,
            ProgressState::Unknown,
        );
        state.edit = rune::TextEdit::new(INPUT_SAMPLE_TEXT);
        let mut rt = Runtime::new(state, view, (390., 240.), Env::new(true, 1.));
        rt.frame(0.);

        {
            let tree = rt.accessibility_tree();
            let input = &tree
                .nodes
                .iter()
                .find(|(_, node)| node.role() == Role::TextInput)
                .expect("wrapped input has an accessibility node")
                .1;
            let supports = |action| input.supports_action(action);

            assert_eq!(input.value(), Some(INPUT_SAMPLE_TEXT));
            assert_eq!(input.is_disabled(), mode == EditMode::Disabled);
            assert_eq!(input.is_read_only(), mode != EditMode::Editable);
            assert_eq!(supports(Action::Focus), mode != EditMode::Disabled);
            assert_eq!(supports(Action::SetValue), mode == EditMode::Editable);
            assert_eq!(
                supports(Action::ReplaceSelectedText),
                mode == EditMode::Editable
            );
            assert_eq!(
                supports(Action::SetTextSelection),
                mode != EditMode::Disabled
            );
        }

        if mode == EditMode::ReadOnly {
            rt.update(|_, tx| tx.focus("field", true));
            rt.frame(0.016);
            rt.key(rune::KeyEvent {
                key: rune::Key::Command('a'),
                mods: rune::Mods::CMD,
            });
            rt.frame(0.032);
            rt.key(rune::KeyEvent {
                key: rune::Key::Command('c'),
                mods: rune::Mods::CMD,
            });
            rt.frame(0.048);
            assert_eq!(
                rt.take_copy_request()
                    .expect("read-only text selection can be copied")
                    .content()
                    .text(),
                INPUT_SAMPLE_TEXT
            );
            rt.ime(Ime::Preedit("replacement".into(), None, Vec::new()));
            rt.frame(0.064);
            rt.ime(Ime::Commit("replacement".into()));
            rt.frame(0.080);
            assert_eq!(rt.state.edit.text, INPUT_SAMPLE_TEXT);
        }

        println!("wrapped_input_mode={mode:?} access_actions_checked");
    }
}

#[test]
fn stable_public_api_intents_toggle_and_input_description() {
    for intent in [Intent::Primary, Intent::Secondary, Intent::Destructive] {
        for toggled in [None, Some(false), Some(true)] {
            for enabled in [false, true] {
                for busy in [false, true] {
                    let mut s = Fixture::new(
                        Consumer::RoamSend,
                        Variant::Wrapped,
                        true,
                        EditMode::Editable,
                        ProgressState::Measured {
                            done: 100,
                            total: 100,
                        },
                    );
                    s.intent = intent;
                    s.toggled = toggled;
                    s.enabled = enabled;
                    s.busy = busy;
                    let mut rt = Runtime::new(s, view, (390., 240.), Env::new(true, 1.));
                    rt.frame(0.);
                    let t = rt.accessibility_tree();
                    let b = t
                        .nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::Button)
                        .unwrap()
                        .1
                        .clone();
                    assert_eq!(b.is_disabled(), !enabled || busy);
                    assert_eq!(b.is_busy(), busy);
                    assert_eq!(
                        b.toggled(),
                        toggled.map(|on| if on {
                            rune::rune_a11y::Toggled::True
                        } else {
                            rune::rune_a11y::Toggled::False
                        }),
                        "{intent:?} {toggled:?} {enabled} {busy}"
                    );
                    let i = t
                        .nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::TextInput)
                        .unwrap()
                        .1
                        .clone();
                    assert_eq!(i.description(), Some("Enter a valid transfer ticket"));
                    assert!(i.is_required());
                    let p = t
                        .nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::ProgressIndicator)
                        .unwrap()
                        .1
                        .clone();
                    assert_eq!(p.value(), Some("Awaiting verification"));
                    let (x, y) = rt.find("action").unwrap();
                    rt.pointer_down(x, y);
                    rt.pointer_up(x, y);
                    rt.frame(0.016);
                    assert_eq!(rt.state.presses, u32::from(enabled && !busy));
                }
            }
        }
    }
}

#[test]
fn locale_switch_keeps_state_and_accessible_progress() {
    for locale in Locale::ALL {
        for consumer in [Consumer::Siftivra, Consumer::RoamSend] {
            for dark in [false, true] {
                let mut s = Fixture::new(
                    consumer,
                    Variant::Wrapped,
                    dark,
                    EditMode::Editable,
                    ProgressState::Measured {
                        done: 100,
                        total: 100,
                    },
                );
                s.locale = locale;
                let mut rt = Runtime::new(s, view, (320., 240.), Env::new(dark, 1.));
                rt.frame(0.);
                let t = rt.accessibility_tree();
                let p = &t
                    .nodes
                    .iter()
                    .find(|(_, n)| n.role() == Role::ProgressIndicator)
                    .unwrap()
                    .1;
                assert_eq!(
                    p.value(),
                    Some(
                        ProgressState::Measured {
                            done: 100,
                            total: 100
                        }
                        .value_text_for(locale)
                        .unwrap()
                        .as_str()
                    )
                );
                assert_eq!(p.numeric_value(), Some(1.));
                rt.update(|_, tx| tx.focus("field", true));
                rt.frame(0.016);
                rt.ime(Ime::Commit("日本語汉字".into()));
                rt.frame(0.016);
                rt.update(|s, _| {
                    s.locale = Locale::En;
                    s.progress = ProgressState::Verified;
                });
                rt.frame(0.016);
                assert_eq!(rt.state.edit.text, "日本語汉字");
                let t = rt.accessibility_tree();
                let p = &t
                    .nodes
                    .iter()
                    .find(|(_, n)| n.role() == Role::ProgressIndicator)
                    .unwrap()
                    .1;
                assert_eq!(p.value(), Some("Verified"));
                println!(
                    "locale_case={:?}/{consumer:?}/{dark} state preserved",
                    locale
                );
            }
        }
    }
}
#[test]
fn synthetic_ime_cancel_reconversion_and_paste_modes() {
    use rune::ClipboardContent;
    for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
        let mut s = Fixture::new(
            Consumer::Siftivra,
            Variant::Wrapped,
            true,
            mode,
            ProgressState::Unknown,
        );
        s.locale = Locale::Ja;
        let mut rt = Runtime::new(s, view, (390., 240.), Env::new(true, 1.));
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("field", true));
        rt.frame(0.016);
        rt.ime(Ime::Preedit("にほん".into(), None, Vec::new()));
        rt.frame(0.016);
        assert!(rt.state.edit.text.is_empty());
        rt.ime(Ime::Preedit("".into(), None, Vec::new()));
        rt.frame(0.016);
        assert!(rt.state.edit.text.is_empty());
        rt.ime(Ime::Commit("日本".into()));
        rt.frame(0.016);
        if mode == EditMode::Editable {
            assert_eq!(rt.state.edit.text, "日本");
            rt.ime(Ime::Select(0.."日本".len()));
            rt.frame(0.016);
            rt.ime(Ime::Commit("你好".into()));
            rt.frame(0.016);
            assert_eq!(rt.state.edit.text, "你好");
        } else {
            assert!(rt.state.edit.text.is_empty());
        }
        rt.update(|_, tx| tx.request_paste());
        rt.frame(0.016);
        for req in rt.take_paste_requests() {
            rt.complete_paste(req.id, Some(ClipboardContent::new(" العربية é 🧪")));
        }
        rt.frame(0.016);
        if mode == EditMode::Editable {
            assert_eq!(rt.state.edit.text, "你好 العربية é 🧪");
        } else {
            assert!(rt.state.edit.text.is_empty());
        }
        println!("synthetic_ime_paste={mode:?} pass");
    }
}

#[test]
fn scoped_api_layout_and_state_remain_compatible() {
    use rune_components::button::{ButtonPresentation, ControlSize, button_with_presentation};
    use rune_components::text_input::{InputConfig, InputWidth, input_with_config};
    fn custom_view(s: &Fixture, _: &mut Cx<Fixture>) -> El {
        let kit = rune_components::theme::kit(sift_theme(s.dark));
        col().child(
            col()
                .key("layout")
                .w(350.)
                .gap(8.)
                .child(button_with_presentation(
                    "action",
                    "Refresh",
                    ButtonState::new(s.enabled)
                        .with_busy(s.busy)
                        .with_toggle(s.toggled),
                    ButtonPresentation {
                        size: s.button_size,
                        help: Some("Refresh feed"),
                        ..Default::default()
                    },
                    &kit,
                    activate,
                ))
                .child(input_with_config(
                    "field",
                    "Search",
                    &s.edit,
                    InputState::new(s.mode).with_validation(true, true),
                    InputConfig {
                        width: s.input_width,
                        ..Default::default()
                    },
                    &kit,
                    edit,
                ))
                .child(
                    rune_components::progress::progress("progress", "Progress", s.progress, &kit)
                        .unwrap(),
                ),
        )
    }
    let mut s = Fixture::new(
        Consumer::Siftivra,
        Variant::Wrapped,
        false,
        EditMode::Editable,
        ProgressState::measured(1, 2).unwrap(),
    );
    s.button_size = ControlSize::Mini;
    let mut rt = Runtime::new(s, custom_view, (390., 240.), Env::new(false, 1.));
    rt.frame(0.);
    let rect = |rt: &Runtime<Fixture>, key: &str| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .expect(key)
            .rect
    };
    let mini = rect(&rt, "action")[3];
    let width = rect(&rt, "field")[2];
    rt.update(|s, _| {
        s.button_size = ControlSize::Regular;
        s.input_width = InputWidth::Fill;
        s.toggled = Some(true);
    });
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    assert!(rect(&rt, "action")[3] > mini);
    assert!(rect(&rt, "field")[2] > width);
    assert!(
        (rect(&rt, "field")[2] - rect(&rt, "layout")[2]).abs() < 1.,
        "field {:?}, layout {:?}",
        rect(&rt, "field"),
        rect(&rt, "layout")
    );
    let tree = rt.accessibility_tree();
    let b = &tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button)
        .unwrap()
        .1;
    assert_eq!(b.toggled(), Some(rune::rune_a11y::Toggled::True));
    let i = &tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextInput)
        .unwrap()
        .1;
    assert!(i.is_required());
    rt.update(|_, tx| tx.focus("field", true));
    rt.frame(0.032);
    rt.ime(Ime::Commit("测试".into()));
    rt.frame(0.048);
    rt.update(|s, _| {
        s.mode = EditMode::ReadOnly;
        s.input_width = InputWidth::KitDefault;
    });
    rt.frame(0.064);
    rt.ime(Ime::Commit("拒绝".into()));
    rt.frame(0.080);
    assert_eq!(rt.state.edit.text, "测试");
    let (x, y) = rt.find("action").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.096);
    assert_eq!(rt.state.presses, 1);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.112);
    assert_eq!(rt.state.presses, 1);
}

#[test]
fn theme_changes_preserve_edit_focus_and_progress() {
    for consumer in [Consumer::RoamSend, Consumer::Siftivra] {
        let mut s = Fixture::new(
            consumer,
            Variant::Wrapped,
            false,
            EditMode::Editable,
            ProgressState::measured(100, 100).unwrap(),
        );
        s.input_width = rune_components::InputWidth::Fill;
        let mut rt = Runtime::new(s, view, (390., 360.), Env::new(false, 1.));
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("field", true));
        rt.frame(0.016);
        rt.ime(Ime::Commit("日本語 العربية".into()));
        rt.frame(0.032);
        rt.set_system_reduced_motion(true);
        rt.set_system_increased_contrast(true);
        rt.set_system_text_scale(1.5);
        rt.update(|s, _| {
            s.preferences.density = Density::Comfortable;
            s.locale = Locale::Ja;
            s.dark = true;
        });
        rt.frame(0.048);
        assert!(rt.reduced_motion());
        assert_eq!(rt.state.edit.text, "日本語 العربية");
        let tree = rt.accessibility_tree();
        let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
        assert_eq!(focused.1.role(), Role::TextInput);
        let p = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::ProgressIndicator)
            .unwrap();
        assert_eq!(p.1.value(), Some("検証待ち"));
        assert_eq!(p.1.numeric_value(), Some(1.));
        rt.set_system_reduced_motion(false);
        rt.update(|s, _| s.preferences.reduced_motion = true);
        rt.frame(0.064);
        assert!(rt.reduced_motion());
        rt.update(|s, _| s.preferences.reduced_motion = false);
        rt.frame(0.080);
        assert!(!rt.reduced_motion());
    }
}

#[test]
fn gallery_controls_are_interactive_and_localized() {
    let s = Fixture::new(
        Consumer::Siftivra,
        Variant::Wrapped,
        false,
        EditMode::Editable,
        ProgressState::Unknown,
    );
    let mut rt = Runtime::new(s, gallery_view, (420., 900.), Env::new(false, 1.));
    rt.frame(0.);
    for key in [
        "theme-density",
        "theme-text",
        "theme-contrast",
        "theme-motion",
        "theme-language",
    ] {
        for _ in 0..30 {
            rt.frame(0.016);
        }
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }
    assert_eq!(rt.state.preferences.density, Density::Compact);
    assert!(
        rt.state.preferences.larger_text
            && rt.state.preferences.increased_contrast
            && rt.state.preferences.reduced_motion
    );
    assert_eq!(rt.state.locale, Locale::ZhHans);
    let tree = rt.accessibility_tree();
    assert!(
        tree.nodes
            .iter()
            .any(|(_, n)| n.label() == Some("减少动态效果: 开"))
    );
    assert!(rt.reduced_motion());
}

#[test]
fn coarse_touch_floor_is_applied_to_actual_controls() {
    let mut s = Fixture::new(
        Consumer::Siftivra,
        Variant::Wrapped,
        false,
        EditMode::Editable,
        ProgressState::Unknown,
    );
    s.button_size = rune_components::ControlSize::Mini;
    s.preferences.density = Density::Compact;
    let mut rt = Runtime::new(s, view, (390., 360.), Env::new(false, 1.));
    rt.set_touch_controls(true);
    rt.frame(0.);
    for key in ["action", "field"] {
        let rect = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap()
            .rect;
        assert!(rect[2] >= 44. && rect[3] >= 44., "{key}: {rect:?}");
    }
}
