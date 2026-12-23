use crate::gallery_view::gallery_view;
use crate::model::{Consumer, Fixture, Variant};
use rune::rune_a11y::{Action, NodeId, Role};
use rune::{Env, Runtime};
use rune_component_contracts::{EditMode, Locale, ProgressState};

fn gallery(progress: ProgressState, locale: Locale) -> Runtime<Fixture> {
    let mut state = Fixture::new(
        Consumer::RoamSend,
        Variant::Wrapped,
        true,
        EditMode::Editable,
        progress,
    );
    state.locale = locale;
    let mut runtime = Runtime::new(state, gallery_view, (420., 900.), Env::new(true, 1.));
    runtime.frame(0.);
    runtime
}

fn click_control(runtime: &mut Runtime<Fixture>, key: &str) {
    let (x, y) = runtime.find(key).expect("Gallery control");
    runtime.pointer_down(x, y);
    runtime.pointer_up(x, y);
    runtime.frame(0.016);
}

fn assert_progress(
    runtime: &Runtime<Fixture>,
    expected: ProgressState,
    locale: Locale,
    identity: &mut Option<NodeId>,
) {
    let tree = runtime.accessibility_tree();
    let progress_nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.author_id() == Some("progress"))
        .collect::<Vec<_>>();
    assert_eq!(progress_nodes.len(), 1, "one progress node has this key");
    let (node_id, node) = progress_nodes[0];
    assert_eq!(node.role(), Role::ProgressIndicator);
    assert_eq!(
        node.value(),
        Some(expected.value_text_for(locale).unwrap().as_str())
    );
    assert_eq!(
        node.numeric_value(),
        expected
            .fraction()
            .unwrap()
            .map(|value| (f64::from(value) * 10_000.).round() / 10_000.)
    );
    assert!(!node.supports_action(Action::Focus));
    assert!(!node.supports_action(Action::SetValue));
    if let Some(previous_id) = identity.as_ref() {
        assert_eq!(node_id, previous_id, "progress NodeId stays stable");
    } else {
        *identity = Some(*node_id);
    }
}

#[test]
fn gallery_cycle_exposes_zero_before_full_and_verified() {
    let mut runtime = gallery(ProgressState::Unknown, Locale::En);
    let mut identity = None;
    let expected_states = [
        ProgressState::Unknown,
        ProgressState::Measured {
            done: 0,
            total: 100,
        },
        ProgressState::Measured {
            done: 50,
            total: 100,
        },
        ProgressState::Measured {
            done: 100,
            total: 100,
        },
        ProgressState::Verified,
        ProgressState::Unknown,
    ];

    for expected in expected_states {
        assert_eq!(runtime.state.progress, expected);
        assert_progress(&runtime, expected, Locale::En, &mut identity);
        click_control(&mut runtime, "progress-state");
    }
}

#[test]
fn gallery_cycle_preserves_partial_total_and_checks_exact_completion() {
    let mut runtime = gallery(
        ProgressState::Measured {
            done: 37,
            total: 80,
        },
        Locale::En,
    );
    let mut identity = None;
    let partial = ProgressState::Measured {
        done: 37,
        total: 80,
    };
    assert_progress(&runtime, partial, Locale::En, &mut identity);
    click_control(&mut runtime, "progress-state");
    let full = ProgressState::Measured {
        done: 80,
        total: 80,
    };
    assert_eq!(runtime.state.progress, full);
    assert_progress(&runtime, full, Locale::En, &mut identity);
    click_control(&mut runtime, "progress-state");
    assert_eq!(runtime.state.progress, ProgressState::Verified);
    assert_progress(&runtime, ProgressState::Verified, Locale::En, &mut identity);

    let mut exact = gallery(
        ProgressState::Measured {
            done: 50,
            total: 50,
        },
        Locale::En,
    );
    click_control(&mut exact, "progress-state");
    assert_eq!(exact.state.progress, ProgressState::Verified);
}

#[test]
fn gallery_locale_change_preserves_progress_state_and_node_id() {
    let mut runtime = gallery(ProgressState::Verified, Locale::En);
    let mut identity = None;
    assert_progress(&runtime, ProgressState::Verified, Locale::En, &mut identity);

    click_control(&mut runtime, "theme-language");
    assert_eq!(runtime.state.locale, Locale::ZhHans);
    assert_eq!(runtime.state.progress, ProgressState::Verified);
    assert_progress(
        &runtime,
        ProgressState::Verified,
        Locale::ZhHans,
        &mut identity,
    );

    click_control(&mut runtime, "progress-state");
    assert_eq!(runtime.state.progress, ProgressState::Unknown);
    assert_progress(
        &runtime,
        ProgressState::Unknown,
        Locale::ZhHans,
        &mut identity,
    );
}
