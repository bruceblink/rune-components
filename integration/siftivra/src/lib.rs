// Product modules are read from the pinned checkout, not copied into this library or its bundle.
#![allow(dead_code)]
#[path = "../../../../source/siftivra/apps/desktop/src/design_system.rs"]
mod design_system;
#[path = "../../../../source/siftivra/apps/desktop/src/ui_kit/mod.rs"]
mod ui_kit;
use design_system::ThemeTokens;
use rune::{Cx, El, Env, Ime, Runtime, TextEdit, col};
use rune_component_contracts::{ButtonState, EditMode, InputState, ProgressState};
use rune_kit_core::{ButtonMetrics, Kit, PaletteSeed};
fn kit(t: ThemeTokens) -> Kit {
    let mut k = Kit::from_palette(PaletteSeed {
        bg: t.canvas,
        fg: t.text,
        accent: t.accent,
    });
    k.c.page = t.canvas;
    k.c.bg_base = t.canvas;
    k.c.layer_01 = t.surface;
    k.c.bg_button_neutral = t.surface;
    k.c.text_base = t.text;
    k.c.text_muted = t.text_secondary;
    k.c.border_base = t.separator;
    k.c.border_focus = t.focus;
    k.c.submit_fg = t.accent_text;
    k.c.success.fg = t.success;
    k.c.warning.fg = t.warning;
    k.c.danger.fg = t.danger;
    let mut sizes = ButtonMetrics::kit(&k);
    sizes.regular.height = 44.;
    sizes.regular.radius = t.radius.control;
    k.metrics.button = Some(sizes);
    k
}
struct State {
    dark: bool,
    shared: bool,
    busy: bool,
    requests: u8,
    search: TextEdit,
}
fn activate(s: &mut State) {
    if !s.busy {
        s.busy = true;
        s.requests += 1;
    }
}
fn lens(s: &mut State) -> &mut TextEdit {
    &mut s.search
}
fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = ThemeTokens::for_appearance(s.dark);
    let k = kit(t);
    let (b, i) = if s.shared {
        (
            rune_components::button(
                "action",
                "Refresh",
                ButtonState {
                    enabled: true,
                    busy: s.busy,
                    toggled: None,
                },
                &k,
                activate,
            ),
            rune_components::input(
                "filter",
                "Search",
                &s.search,
                InputState {
                    mode: EditMode::Editable,
                    required: false,
                    invalid: false,
                },
                &k,
                lens,
            ),
        )
    } else {
        let mut semantics = ui_kit::ControlSemantics::interactive();
        semantics.loading = s.busy;
        (
            ui_kit::button("action", "Refresh", t, semantics).on_press(activate),
            ui_kit::text_field(
                &s.search,
                rune::tok::TextStyle::new(13., 400.),
                "filter",
                "Search",
                "Search",
                t,
            )
            .on_edit(lens),
        )
    };
    col().gap(12.).child(b).child(i).child(
        rune_components::progress("progress", "Refresh status", ProgressState::Unknown, &k)
            .unwrap(),
    )
}
#[test]
fn actual_product_adapter_and_theme_comparison() {
    for dark in [true, false] {
        for shared in [false, true] {
            let t = ThemeTokens::for_appearance(dark);
            let k = kit(t);
            assert_eq!(k.c.page, t.canvas);
            assert_eq!(k.c.border_focus, t.focus);
            let mut rt = Runtime::new(
                State {
                    dark,
                    shared,
                    busy: false,
                    requests: 0,
                    search: TextEdit::default(),
                },
                view,
                (390., 240.),
                Env::new(dark, 1.),
            );
            rt.frame(0.);
            let (x, y) = rt.find("action").unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.016);
            let (x, y) = rt.find("action").unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.032);
            assert_eq!(rt.state.requests, 1);
            rt.update(|_, tx| tx.focus("filter", true));
            rt.frame(0.048);
            rt.ime(Ime::Preedit("检".into(), None, Vec::new()));
            rt.ime(Ime::Commit("检索".into()));
            rt.frame(0.064);
            assert_eq!(rt.state.search.text, "检索");
            let tree = rt.accessibility_tree();
            let b = tree
                .nodes
                .iter()
                .find(|(_, n)| n.role() == rune::rune_a11y::Role::Button)
                .unwrap();
            assert!(b.1.is_disabled());
            assert_eq!(b.1.is_busy(), shared);
            println!(
                "Siftivra actual adapter/theme: dark={dark} shared={shared} requests={} busy={} tree={tree:?}",
                rt.state.requests,
                b.1.is_busy()
            );
        }
    }
}
