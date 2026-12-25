use crate::gallery_view::gallery_view;
use crate::model::{Consumer, Fixture, Variant};
use rune::rune_a11y::{Action, Live, Role};
use rune::{Env, Runtime};
use rune_component_contracts::{EditMode, Locale, ProgressState};
use rune_components::{NoticeError, NoticeTone, status_badge};

#[test]
fn status_badges_are_static_noninteractive_and_labelled_in_gallery() {
    for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant, Locale::Ja] {
        for dark in [false, true] {
            let mut s = Fixture::new(
                Consumer::Siftivra,
                Variant::Wrapped,
                dark,
                EditMode::Editable,
                ProgressState::Unknown,
            );
            s.locale = locale;
            s.badge_story = true;
            s.preferences.larger_text = true;
            s.preferences.increased_contrast = true;
            let mut rt = Runtime::new(s, gallery_view, (320., 650.), Env::new(dark, 1.));
            rt.frame(0.);
            let tree = rt.accessibility_tree();
            for key in [
                "badge-siftivra",
                "badge-roamsend",
                "badge-pap",
                "badge-info",
                "badge-error",
            ] {
                let (_, node) = tree
                    .nodes
                    .iter()
                    .find(|(_, n)| n.author_id() == Some(key))
                    .expect(key);
                assert_eq!(node.role(), Role::Note);
                assert_eq!(node.live().unwrap_or(Live::Off), Live::Off);
                assert!(node.label().is_some_and(|label| !label.trim().is_empty()));
                assert_eq!(node.language(), Some(locale.tag()));
                assert!(!node.supports_action(Action::Focus), "{key}");
                assert!(!node.supports_action(Action::Click), "{key}");
            }
        }
    }
}

#[test]
fn badge_rejects_blank_identity_or_message() {
    let k = rune_components::kit(rune_component_contracts::sift_theme(true));
    assert!(matches!(
        status_badge("", "Ready", NoticeTone::Info, &k),
        Err(NoticeError::BlankKey)
    ));
    assert!(matches!(
        status_badge("status", " ", NoticeTone::Info, &k),
        Err(NoticeError::BlankMessage)
    ));
}
