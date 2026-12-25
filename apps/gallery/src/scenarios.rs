use rune::rune_a11y::Role;
use rune::{Env, Ime, Runtime};
use rune_component_contracts::{
    Density, EditMode, Intent, Locale, ProgressState, ThemePreferences,
};

use crate::component_view::view;
use crate::model::{Consumer, Fixture, INPUT_SAMPLE_TEXT, Variant};
use crate::runtime::NativeWorkload;

fn probe(c: Consumer, v: Variant, dark: bool, mode: EditMode, progress: ProgressState, width: f32) {
    let mut rt = Runtime::new(
        Fixture::new(c, v, dark, mode, progress),
        view,
        (width, 240.),
        Env::new(dark, 1.),
    );
    rt.frame(0.);
    let (x, y) = rt.find("action").expect("button mounted");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    assert_eq!(rt.state.presses, 1);
    let (x, y) = rt.find("action").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.032);
    assert_eq!(rt.state.presses, 1);
    rt.update(|_, tx| tx.focus("field", false));
    rt.frame(0.048);
    rt.ime(Ime::Preedit("汉".into(), None, Vec::new()));
    rt.frame(0.064);
    rt.ime(Ime::Commit("汉字".into()));
    rt.frame(0.080);
    assert_eq!(
        rt.state.edit.text,
        if mode == EditMode::Editable {
            "汉字"
        } else {
            ""
        }
    );
    let t = rt.accessibility_tree();
    if width == 390. && mode == EditMode::Editable && progress == ProgressState::Unknown {
        println!("tree={c:?}/{v:?}/dark={dark}: {t:?}");
    }
    let node = |role| {
        &t.nodes
            .iter()
            .find(|(_, n)| n.role() == role)
            .expect("role")
            .1
    };
    let b = node(Role::Button);
    let i = node(Role::TextInput);
    let p = node(Role::ProgressIndicator);
    assert!(b.is_disabled());
    assert_eq!(b.is_busy(), !matches!(v, Variant::Kit));
    if mode != EditMode::Disabled {
        assert_eq!(i.is_read_only(), mode == EditMode::ReadOnly);
    }
    assert_eq!(i.is_disabled(), mode == EditMode::Disabled);
    assert_eq!(
        p.numeric_value(),
        progress.fraction().unwrap().map(f64::from)
    );
    if matches!(v, Variant::Wrapped) {
        assert_eq!(p.value(), Some(progress.value_text().unwrap().as_str()));
    }
    println!(
        "case={c:?}/{v:?}/dark={dark}/{mode:?}/{progress:?}/width={width} busy={} presses={} input={:?} progress={:?} value={:?}",
        b.is_busy(),
        rt.state.presses,
        rt.state.edit.text,
        p.numeric_value(),
        p.value()
    );
}
pub(super) fn suite() {
    for c in [Consumer::Siftivra, Consumer::RoamSend] {
        for v in [Variant::Raw, Variant::Kit, Variant::Wrapped] {
            for dark in [false, true] {
                for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
                    for p in [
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
                    ] {
                        for width in [320., 390., 900.] {
                            probe(c, v, dark, mode, p, width);
                        }
                    }
                }
            }
        }
    }
}
pub(super) fn init() -> Fixture {
    let consumer = if std::env::var("GALLERY_PRODUCT").as_deref() == Ok("roam") {
        Consumer::RoamSend
    } else {
        Consumer::Siftivra
    };
    let dark = std::env::var("GALLERY_THEME").as_deref() != Ok("light");
    let progress = if matches!(consumer, Consumer::RoamSend) {
        ProgressState::Measured {
            done: 50,
            total: 100,
        }
    } else {
        ProgressState::Unknown
    };
    let mode = match std::env::var("GALLERY_INPUT").as_deref() {
        Ok("readonly") => EditMode::ReadOnly,
        Ok("disabled") => EditMode::Disabled,
        _ => EditMode::Editable,
    };
    let progress = match std::env::var("GALLERY_PROGRESS").as_deref() {
        Ok("unknown") => ProgressState::Unknown,
        Ok("zero") => ProgressState::Measured {
            done: 0,
            total: 100,
        },
        Ok("full") => ProgressState::Measured {
            done: 100,
            total: 100,
        },
        Ok("verified") => ProgressState::Verified,
        _ => progress,
    };
    let mut s = Fixture::new(consumer, Variant::Wrapped, dark, mode, progress);
    if std::env::var("GALLERY_INPUT_SAMPLE").as_deref() == Ok("1") {
        s.edit = rune::TextEdit::new(INPUT_SAMPLE_TEXT);
    }
    s.busy = std::env::var("GALLERY_BUSY").as_deref() == Ok("1");
    s.enabled = std::env::var("GALLERY_DISABLED").as_deref() != Ok("1");
    s.intent = match std::env::var("GALLERY_INTENT").as_deref() {
        Ok("primary") => Intent::Primary,
        Ok("destructive") => Intent::Destructive,
        _ => Intent::Secondary,
    };
    s.button_size = match std::env::var("GALLERY_BUTTON_SIZE").as_deref() {
        Ok("mini") => rune_components::ControlSize::Mini,
        Ok("small") => rune_components::ControlSize::Small,
        Ok("large") => rune_components::ControlSize::Large,
        Ok("extra-large") => rune_components::ControlSize::ExtraLarge,
        _ => rune_components::ControlSize::Regular,
    };
    s.input_width = if std::env::var("GALLERY_INPUT_WIDTH").as_deref() == Ok("fill") {
        rune_components::InputWidth::Fill
    } else {
        rune_components::InputWidth::KitDefault
    };
    s.toggled = match std::env::var("GALLERY_TOGGLED").as_deref() {
        Ok("1") => Some(true),
        Ok("0") => Some(false),
        _ => None,
    };
    if let Ok(tag) = std::env::var("GALLERY_LOCALE") {
        s.locale = Locale::from_tag(&tag).unwrap_or_else(|| {
            eprintln!("unsupported GALLERY_LOCALE={tag}; explicit English fallback");
            Locale::En
        });
    }
    if let Ok(rate) = std::env::var("GALLERY_PERF_HZ") {
        s.perf = rate.parse().ok().and_then(NativeWorkload::new);
        if s.perf.is_none() {
            eprintln!("GALLERY_PERF_HZ must be 10 or 60");
        }
    }
    s.components_story = std::env::var("GALLERY_STORY").as_deref() == Ok("components");
    s.notice_story = std::env::var("GALLERY_STORY").as_deref() == Ok("notice");
    s.badge_story = std::env::var("GALLERY_STORY").as_deref() == Ok("status-badge");
    s.preferences = ThemePreferences {
        density: match std::env::var("GALLERY_DENSITY").as_deref() {
            Ok("compact") => Density::Compact,
            Ok("comfortable") => Density::Comfortable,
            _ => Density::Reference,
        },
        larger_text: std::env::var("GALLERY_LARGER_TEXT").as_deref() == Ok("1"),
        increased_contrast: std::env::var("GALLERY_HIGH_CONTRAST").as_deref() == Ok("1"),
        reduced_motion: std::env::var("GALLERY_REDUCED_MOTION").as_deref() == Ok("1"),
    };
    s
}
