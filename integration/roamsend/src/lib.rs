#![allow(dead_code)]
mod product_model {
    include!(concat!(env!("OUT_DIR"), "/product_slice.rs"));
}
use product_model::{Progress, TransferPhase};
use rune::{Color, Cx, El, TextEdit, col};
#[cfg(test)]
use rune::{Env, Ime, Runtime};
use rune_component_contracts::{ButtonState, EditMode, InputState, ProgressState};
use rune_kit_core::{ButtonMetrics, Kit, PaletteSeed};
const PROTOTYPE: &str =
    include_str!("../../../../source/roamsend-pr9/prototypes/native-transfer-workspace/styles.css");
fn role_color(dark: bool, role: &str) -> Color {
    let block = if dark {
        PROTOTYPE.split_once("}").unwrap().0
    } else {
        let at = PROTOTYPE.find("color-scheme: light;").unwrap();
        PROTOTYPE[at..].split_once("}").unwrap().0
    };
    let prefix = format!("--{role}:");
    let raw = block
        .lines()
        .find_map(|l| l.trim().strip_prefix(&prefix))
        .or_else(|| {
            PROTOTYPE
                .split_once("}")
                .unwrap()
                .0
                .lines()
                .find_map(|l| l.trim().strip_prefix(&prefix))
        })
        .unwrap()
        .trim()
        .trim_end_matches(';')
        .trim_start_matches('#');
    Color::srgb(u32::from_str_radix(raw, 16).unwrap())
}
fn kit(dark: bool) -> Kit {
    let c = |s| role_color(dark, s);
    let mut k = Kit::from_palette(PaletteSeed {
        bg: c("canvas"),
        fg: c("text"),
        accent: c("accent"),
    });
    k.c.page = c("canvas");
    k.c.bg_base = c("canvas");
    k.c.layer_01 = c("surface");
    k.c.bg_button_neutral = c("surface");
    k.c.text_base = c("text");
    k.c.text_muted = c("muted");
    k.c.border_base = c("line");
    k.c.border_focus = c("accent");
    k.c.submit_fg = c("accent-ink");
    k.c.warning.fg = c("warning");
    k.c.danger.fg = c("danger");
    let mut m = ButtonMetrics::kit(&k);
    m.regular.height = 44.;
    k.metrics.button = Some(m);
    k
}
fn project(p: &Progress, phase: TransferPhase, verified: bool) -> ProgressState {
    if verified && phase == TransferPhase::Completed && p.total == p.processed {
        ProgressState::Verified
    } else if p.total == 0 {
        ProgressState::Unknown
    } else {
        ProgressState::Measured {
            done: p.processed,
            total: p.total,
        }
    }
}
struct State {
    dark: bool,
    phase: TransferPhase,
    progress: Progress,
    verified: bool,
    ticket: TextEdit,
    requests: u8,
}
fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = kit(s.dark);
    col()
        .gap(12.)
        .child(rune_components::button(
            "receive",
            "Receive",
            ButtonState {
                enabled: true,
                busy: s.phase.is_active(),
                toggled: None,
            },
            &k,
            |s: &mut State| {
                if !s.phase.is_active() {
                    s.phase = TransferPhase::Connecting;
                    s.requests += 1;
                }
            },
        ))
        .child(rune_components::input(
            "ticket",
            "Ticket",
            &s.ticket,
            InputState {
                mode: if s.phase.is_active() {
                    EditMode::ReadOnly
                } else {
                    EditMode::Editable
                },
                invalid: false,
                required: true,
            },
            &k,
            |s: &mut State| &mut s.ticket,
        ))
        .child(
            rune_components::progress(
                "progress",
                "Transfer progress",
                project(&s.progress, s.phase, s.verified),
                &k,
            )
            .unwrap(),
        )
}
#[test]
fn actual_progress_slice_and_prototype() {
    for dark in [false, true] {
        let mut rt = Runtime::new(
            State {
                dark,
                phase: TransferPhase::Idle,
                progress: Progress::default(),
                verified: false,
                ticket: TextEdit::default(),
                requests: 0,
            },
            view,
            (390., 240.),
            Env::new(dark, 1.),
        );
        rt.frame(0.);
        assert_eq!(rt.state.progress.percentage(), 0.);
        let p = |rt: &Runtime<State>| {
            rt.accessibility_tree()
                .nodes
                .iter()
                .find(|(_, n)| n.role() == rune::rune_a11y::Role::ProgressIndicator)
                .unwrap()
                .1
                .numeric_value()
        };
        assert_eq!(p(&rt), None);
        rt.update(|_, tx| tx.focus("ticket", true));
        rt.frame(0.016);
        rt.ime(Ime::Commit("synthetic".into()));
        rt.frame(0.032);
        assert_eq!(rt.state.ticket.text, "synthetic");
        let (x, y) = rt.find("receive").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.048);
        let (x, y) = rt.find("receive").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.064);
        assert_eq!(rt.state.requests, 1);
        assert!(rt.state.phase.is_active());
        rt.update(|_, tx| tx.focus("ticket", true));
        rt.frame(0.068);
        rt.ime(Ime::Commit("must-not-append".into()));
        rt.frame(0.072);
        assert_eq!(rt.state.ticket.text, "synthetic");
        rt.update(|s, _| {
            s.progress.processed = 100;
            s.progress.total = 100;
            s.phase = TransferPhase::Finalizing;
        });
        rt.frame(0.080);
        assert_eq!(p(&rt), Some(1.));
        assert!(!project(&rt.state.progress, rt.state.phase, false).is_verified());
        rt.update(|s, _| {
            s.verified = true;
            s.phase = TransferPhase::Completed;
        });
        rt.frame(0.096);
        assert!(project(&rt.state.progress, rt.state.phase, true).is_verified());
        println!(
            "RoamSend actual phase/progress slice + prototype dark={dark} requests={} tree={:?}",
            rt.state.requests,
            rt.accessibility_tree()
        );
    }
    assert!(
        project(
            &Progress {
                processed: 2,
                total: 1,
                ..Default::default()
            },
            TransferPhase::Finalizing,
            false
        )
        .fraction()
        .is_err()
    );
}

#[test]
fn stale_verification_cannot_override_phase_or_invalid_measurement() {
    let mut p = Progress {
        processed: 10,
        total: 10,
        ..Default::default()
    };
    for phase in [
        TransferPhase::Idle,
        TransferPhase::Finalizing,
        TransferPhase::Failed,
        TransferPhase::Stopping,
    ] {
        assert!(!project(&p, phase, true).is_verified());
    }
    assert!(project(&p, TransferPhase::Completed, true).is_verified());
    assert!(!project(&p, TransferPhase::Completed, false).is_verified());
    p.processed = 11;
    assert!(
        project(&p, TransferPhase::Completed, true)
            .fraction()
            .is_err()
    );
    p.processed = 9;
    assert!(!project(&p, TransferPhase::Completed, true).is_verified());
}

#[test]
fn actual_prototype_border_is_not_a_control_outline() {
    use rune_component_contracts::contrast;
    let rgb = |c: Color| {
        let [r, g, b, a] = c.premul_srgb(1.);
        assert_eq!(a, 1.);
        [r, g, b].map(|v| (v.clamp(0., 1.) * 255.).round() as u8)
    };
    for dark in [false, true] {
        let ratio = contrast(
            rgb(role_color(dark, "line")),
            rgb(role_color(dark, "surface")),
        );
        println!("RoamSend dark={dark} decorative line/surface contrast={ratio:.3}");
        assert!(
            ratio < 3.,
            "source line changed; review control outline mapping"
        );
    }
}
