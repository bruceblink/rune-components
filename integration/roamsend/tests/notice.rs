// G4.1 local development probe; no product code or prototype assets are copied.
#![allow(dead_code)]
mod product_model {
    include!(concat!(env!("OUT_DIR"), "/product_slice.rs"));
}
use product_model::TransferPhase;
use rune::rune_a11y::{Live, Role};
use rune::{Cx, El, Env, Runtime};
use rune_components::{NoticeAnnouncement as A, NoticeState, NoticeTone as T, notice};
use rune_kit_core::Kit;

const PROTOTYPE: &str =
    include_str!("../../../../source/roamsend-pr9/prototypes/native-transfer-workspace/index.html");
struct State(TransferPhase, bool);
fn view(s: &State, _: &mut Cx<State>) -> El {
    // This mapping is probe-only; the real product remains owner of its transfer outcome.
    let (tone, message) = match s.0 {
        TransferPhase::Failed => (T::Error, "Transfer failed"),
        TransferPhase::Completed => (T::Success, "Transfer completed"),
        TransferPhase::Finalizing => (T::Info, "Finalizing transfer"),
        _ => (T::Info, "Transfer status"),
    };
    notice(
        "transfer",
        message,
        NoticeState::new(tone, A::Polite),
        &Kit::neutral(s.1),
    )
    .unwrap()
}
#[test]
fn exact_product_phase_projection_is_not_a_verification_signal() {
    assert!(PROTOTYPE.contains("role=\"status\" aria-live=\"polite\""));
    assert!(PROTOTYPE.contains("id=\"ticket-error\" role=\"alert\""));
    for dark in [false, true] {
        let mut rt = Runtime::new(
            State(TransferPhase::Finalizing, dark),
            view,
            (320., 180.),
            Env::new(dark, 1.),
        );
        rt.frame(0.);
        for (phase, label) in [
            (TransferPhase::Finalizing, "Finalizing transfer"),
            (TransferPhase::Failed, "Transfer failed"),
            (TransferPhase::Completed, "Transfer completed"),
        ] {
            rt.update(|s, _| s.0 = phase);
            rt.frame(0.016);
            let tree = rt.accessibility_tree();
            let n = &tree
                .nodes
                .iter()
                .find(|(_, n)| {
                    n.role() == Role::Status && n.label().is_some_and(|l| !l.trim().is_empty())
                })
                .unwrap()
                .1;
            assert_eq!(n.live(), Some(Live::Polite));
            assert_eq!(n.label(), Some(label));
            assert!(
                !tree
                    .nodes
                    .iter()
                    .any(|(_, n)| n.role() == Role::ProgressIndicator)
            );
        }
    }
}
