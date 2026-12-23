use rune::rune_a11y::Role;
use rune::{Cx, El, Env, Runtime};
use rune_component_contracts::{EditMode, Locale, ProgressState};

use crate::gallery_view::gallery_view;
use crate::model::{Consumer, Fixture, Variant};
use crate::theme::theme_spec;

#[test]
fn notice_accessibility_and_live_policy() {
    use rune::rune_a11y::Live;
    use rune_components::{
        NoticeAnnouncement as A, NoticeState, NoticeTone as T, notice_with_locale,
    };

    fn view(s: &Fixture, _: &mut Cx<Fixture>) -> El {
        let k = rune_components::kit(theme_spec(s));
        notice_with_locale(
            "notice",
            if s.busy {
                "Error: connection failed"
            } else {
                "Offline: local data remains available"
            },
            NoticeState::new(
                if s.busy { T::Error } else { T::Offline },
                if s.enabled { A::Polite } else { A::Assertive },
            ),
            s.locale,
            &k,
        )
        .unwrap()
    }
    for dark in [false, true] {
        let s = Fixture::new(
            Consumer::RoamSend,
            Variant::Wrapped,
            dark,
            EditMode::Editable,
            ProgressState::Unknown,
        );
        let mut rt = Runtime::new(s, view, (320., 180.), Env::new(dark, 1.));
        rt.frame(0.);
        let tree = rt.accessibility_tree();
        let (id, n) = tree
            .nodes
            .iter()
            .find(|(_, n)| {
                n.role() == Role::Status && n.label().is_some_and(|l| !l.trim().is_empty())
            })
            .unwrap();
        assert_eq!(n.live(), Some(Live::Polite));
        assert_eq!(n.label(), Some("Offline: local data remains available"));
        let id = *id;
        rt.update(|s, _| {
            s.busy = true;
            s.enabled = false;
        });
        rt.frame(0.016);
        let tree = rt.accessibility_tree();
        let (next, n) = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Alert)
            .unwrap();
        assert_eq!(*next, id);
        assert_eq!(n.live(), Some(Live::Assertive));
        assert_eq!(n.label(), Some("Error: connection failed"));
    }
}

#[test]
fn notice_gallery_has_static_and_live_roles_and_wraps() {
    use rune::rune_a11y::Live;
    for locale in Locale::ALL {
        for dark in [false, true] {
            let mut s = Fixture::new(
                Consumer::Siftivra,
                Variant::Wrapped,
                dark,
                EditMode::Editable,
                ProgressState::Unknown,
            );
            s.locale = locale;
            s.notice_story = true;
            s.preferences.larger_text = true;
            s.preferences.increased_contrast = true;
            let mut rt = Runtime::new(s, gallery_view, (320., 650.), Env::new(dark, 1.));
            rt.frame(0.);
            let tree = rt.accessibility_tree();
            for (role, live, count) in [
                (Role::Note, Live::Off, 2),
                (Role::Status, Live::Polite, 2),
                (Role::Alert, Live::Assertive, 1),
            ] {
                let nodes: Vec<_> = tree
                    .nodes
                    .iter()
                    .filter(|(_, n)| {
                        n.role() == role && n.label().is_some_and(|l| !l.trim().is_empty())
                    })
                    .collect();
                assert_eq!(nodes.len(), count, "{locale:?}/{dark}/{role:?}");
                for (_, n) in nodes {
                    assert_eq!(n.live().unwrap_or(Live::Off), live);
                    assert!(n.label().is_some_and(|label| !label.trim().is_empty()));
                }
            }
            let elements = rt.elements();
            for key in [
                "notice-info",
                "notice-success",
                "notice-warning",
                "notice-error",
                "notice-offline",
            ] {
                let r = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(key))
                    .unwrap()
                    .rect;
                assert!(
                    r[0] >= 0. && r[0] + r[2] <= 320.1 && r[3] > 0. && r[1] + r[3] <= 650.1,
                    "{key}: {r:?}"
                );
            }
        }
    }
}
