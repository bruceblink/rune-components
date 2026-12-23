use rune_component_contracts::{roam_theme, sift_theme};

use crate::model::{Consumer, Fixture};

pub(super) fn theme_spec(s: &Fixture) -> rune_components::ThemeSpec {
    if matches!(s.consumer, Consumer::RoamSend) {
        roam_theme(s.dark)
    } else {
        sift_theme(s.dark)
    }
}
