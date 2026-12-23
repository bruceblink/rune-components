// G4.1 local development probe; deliberately separate from the immutable G3.3 candidate.
#![allow(dead_code)]
#[path = "../../../../source/siftivra/apps/desktop/src/design_system.rs"]
mod design_system;
#[path = "../../../../source/siftivra/apps/desktop/src/ui_kit/mod.rs"]
mod ui_kit;
use design_system::ThemeTokens;
use rune::rune_a11y::{Live, Role};
use rune::{Cx, El, Env, Runtime, col};
use rune_components::{NoticeAnnouncement, NoticeState, NoticeTone, notice};
use rune_kit_core::{Kit, PaletteSeed};
use ui_kit::NoticeTone as ProductTone;

fn map(tone: ProductTone) -> NoticeTone {
    match tone {
        ProductTone::Info => NoticeTone::Info,
        ProductTone::Success => NoticeTone::Success,
        ProductTone::Warning => NoticeTone::Warning,
        ProductTone::Error => NoticeTone::Error,
        ProductTone::Offline => NoticeTone::Offline,
    }
}
struct State {
    tone: ProductTone,
    dark: bool,
}
fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = ThemeTokens::for_appearance(s.dark);
    let k = Kit::from_palette(PaletteSeed {
        bg: t.canvas,
        fg: t.text,
        accent: t.accent,
    });
    let message = match s.tone {
        ProductTone::Info => "Information",
        ProductTone::Success => "Refresh complete",
        ProductTone::Warning => "Refresh delayed",
        ProductTone::Error => "Refresh failed",
        ProductTone::Offline => "Offline: cached data available",
    };
    col()
        .child(ui_kit::status_notice("original", message, s.tone, t))
        .child(
            notice(
                "shared",
                message,
                NoticeState::new(map(s.tone), NoticeAnnouncement::Polite),
                &k,
            )
            .unwrap(),
        )
}
#[test]
fn exact_product_notice_tones_match_polite_status_semantics() {
    for dark in [false, true] {
        for tone in [
            ProductTone::Info,
            ProductTone::Success,
            ProductTone::Warning,
            ProductTone::Error,
            ProductTone::Offline,
        ] {
            let mut rt = Runtime::new(State { tone, dark }, view, (320., 260.), Env::new(dark, 1.));
            rt.frame(0.);
            let tree = rt.accessibility_tree();
            let nodes: Vec<_> = tree
                .nodes
                .iter()
                .filter(|(_, n)| {
                    n.role() == Role::Status && n.label().is_some_and(|l| !l.trim().is_empty())
                })
                .collect();
            assert_eq!(nodes.len(), 2);
            assert_eq!(nodes[0].1.label(), nodes[1].1.label());
            assert!(nodes.iter().all(|(_, n)| n.live() == Some(Live::Polite)));
        }
    }
}
