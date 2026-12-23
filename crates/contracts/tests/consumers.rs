use rune_component_contracts::*;
use std::cell::Cell;
#[test]
fn sift_refresh_busy_rejects_duplicate() {
    let calls = Cell::new(0);
    let mut state = ButtonState {
        enabled: true,
        busy: false,
        toggled: None,
    };
    assert!(state.dispatch(|| calls.set(calls.get() + 1)));
    state.busy = true;
    assert!(!state.dispatch(|| calls.set(calls.get() + 1)));
    assert_eq!(calls.get(), 1);
}
#[test]
fn roam_receive_requires_authorization_and_not_busy() {
    let calls = Cell::new(0);
    for enabled in [false, true] {
        for busy in [false, true] {
            let b = ButtonState {
                enabled,
                busy,
                toggled: None,
            };
            assert_eq!(b.dispatch(|| calls.set(calls.get() + 1)), enabled && !busy);
        }
    }
    assert_eq!(calls.get(), 1);
}
#[test]
fn sift_search_and_roam_ticket_modes() {
    for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
        for invalid in [false, true] {
            let s = InputState {
                mode,
                invalid,
                required: true,
            };
            assert_eq!(s.editable(), mode == EditMode::Editable);
            assert_eq!(s.focusable(), mode != EditMode::Disabled);
            assert_eq!(s.invalid, invalid);
        }
    }
}
#[test]
fn unknown_feed_refresh_or_waiting_peer_is_not_zero_percent() {
    assert_eq!(ProgressState::Unknown.fraction(), Ok(None));
    assert!(!ProgressState::Unknown.is_verified());
}
#[test]
fn transferred_bytes_not_verified_completion() {
    let p = ProgressState::Measured {
        done: 99,
        total: 100,
    };
    assert_eq!(p.fraction(), Ok(Some(0.99)));
    let p = ProgressState::Measured {
        done: 100,
        total: 100,
    };
    assert_eq!(p.fraction(), Ok(Some(1.0)));
    assert!(!p.is_verified());
    assert!(ProgressState::Verified.is_verified());
}
#[test]
fn invalid_counter_fail_closed() {
    assert_eq!(
        ProgressState::Measured { done: 0, total: 0 }.fraction(),
        Err(ProgressError::ZeroTotal)
    );
    assert_eq!(
        ProgressState::Measured { done: 2, total: 1 }.fraction(),
        Err(ProgressError::Excess)
    );
}
#[test]
fn theme_is_a_consumer_choice() {
    for dark in [true, false] {
        let s = sift_theme(dark);
        let r = roam_theme(dark);
        assert_ne!(s.accent, r.accent);
        assert_eq!(s.dark, r.dark);
        assert_eq!(s.button_height, 44.);
    }
    assert_ne!(roam_theme(false).canvas, roam_theme(true).canvas);
}
#[test]
fn disabled_toggle_is_not_activated() {
    let b = ButtonState {
        enabled: false,
        busy: false,
        toggled: Some(true),
    };
    assert!(!b.dispatch(|| panic!("disabled toggle")));
}

#[test]
fn reference_themes_pass_opaque_contrast_and_geometry() {
    for dark in [false, true] {
        for spec in [sift_theme(dark), roam_theme(dark)] {
            let theme = SemanticTheme::from(spec);
            assert_eq!(theme.validate(), Ok(()), "{theme:?}");
        }
    }
}
#[test]
fn invalid_theme_fails_closed() {
    let mut theme = SemanticTheme::from(sift_theme(false));
    theme.field_height = f32::NAN;
    assert_eq!(theme.validate(), Err(ThemeError::Geometry));
    let mut theme = SemanticTheme::from(sift_theme(false));
    theme.palette.on_accent = theme.base.accent;
    assert_eq!(
        theme.validate(),
        Err(ThemeError::Contrast("on-accent/accent"))
    );
}
#[test]
fn exact_progress_copy_distinguishes_verified_and_full_measurement() {
    assert_eq!(ProgressState::Unknown.value_text().unwrap(), "Waiting");
    assert_eq!(
        ProgressState::Measured {
            done: 0,
            total: 100
        }
        .value_text()
        .unwrap(),
        "0 / 100"
    );
    assert_eq!(
        ProgressState::Measured {
            done: 100,
            total: 100
        }
        .value_text()
        .unwrap(),
        "Awaiting verification"
    );
    assert_eq!(ProgressState::Verified.value_text().unwrap(), "Verified");
    assert!(
        ProgressState::Measured { done: 1, total: 0 }
            .value_text()
            .is_err()
    );
    assert!(
        !ProgressState::Measured {
            done: u64::MAX - 1,
            total: u64::MAX
        }
        .is_verified()
    );
}

#[test]
fn locale_catalogs_keep_progress_semantics_and_exact_counts() {
    for (locale, unknown, full, verified) in [
        (Locale::En, "Waiting", "Awaiting verification", "Verified"),
        (Locale::ZhHans, "等待进度", "等待验证", "已验证"),
        (Locale::ZhHant, "等待進度", "等待驗證", "已驗證"),
        (Locale::Ja, "待機中", "検証待ち", "検証済み"),
    ] {
        assert_eq!(Locale::from_tag(locale.tag()), Some(locale));
        assert_eq!(
            ProgressState::Unknown.value_text_for(locale).unwrap(),
            unknown
        );
        assert_eq!(
            ProgressState::Measured {
                done: 100,
                total: 100
            }
            .value_text_for(locale)
            .unwrap(),
            full
        );
        assert_eq!(
            ProgressState::Verified.value_text_for(locale).unwrap(),
            verified
        );
        assert_ne!(full, verified);
        assert_eq!(
            ProgressState::Measured {
                done: 0,
                total: 100
            }
            .value_text_for(locale)
            .unwrap(),
            "0 / 100"
        );
        assert_eq!(
            ProgressState::Measured {
                done: u64::MAX - 1,
                total: u64::MAX
            }
            .value_text_for(locale)
            .unwrap(),
            "99%"
        );
        assert_eq!(
            ProgressState::Measured { done: 1, total: 0 }.value_text_for(locale),
            Err(ProgressError::ZeroTotal)
        );
        assert_eq!(
            ProgressState::Measured { done: 2, total: 1 }.value_text_for(locale),
            Err(ProgressError::Excess)
        );
    }
}
#[test]
fn catalog_selection_and_typed_message_are_explicit() {
    assert_eq!(Locale::from_tag("ZH-hans"), Some(Locale::ZhHans));
    assert_eq!(Locale::from_tag("zh-TW"), None); // negotiation belongs to the application
    assert_eq!(Locale::from_tag("ar"), None);
    assert_eq!(Locale::from_tag(""), None);
    assert_eq!(
        ProgressState::Measured { done: 1, total: 1 }.message(),
        Ok(ProgressMessage::AwaitingVerification)
    );
    assert_eq!(
        ProgressState::Verified.message(),
        Ok(ProgressMessage::Verified)
    );
    let err: &dyn std::error::Error = &ProgressError::ZeroTotal;
    assert!(!err.to_string().is_empty());
}

#[test]
fn constructors_preserve_existing_literal_contracts() {
    use rune_component_contracts::{button, text_input};
    for enabled in [false, true] {
        for busy in [false, true] {
            for toggled in [None, Some(false), Some(true)] {
                assert_eq!(
                    button::ButtonState::new(enabled)
                        .with_busy(busy)
                        .with_toggle(toggled),
                    ButtonState {
                        enabled,
                        busy,
                        toggled
                    }
                );
            }
        }
    }
    for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
        for invalid in [false, true] {
            for required in [false, true] {
                assert_eq!(
                    text_input::InputState::new(mode).with_validation(invalid, required),
                    InputState {
                        mode,
                        invalid,
                        required
                    }
                );
            }
        }
    }
}

#[test]
fn measured_constructor_and_exact_completion_are_not_float_rounding() {
    use rune_component_contracts::progress::ProgressState as ScopedProgress;
    assert_eq!(
        ScopedProgress::measured(0, 0),
        Err(ProgressError::ZeroTotal)
    );
    assert_eq!(ScopedProgress::measured(2, 1), Err(ProgressError::Excess));
    let near = ScopedProgress::measured(u64::MAX - 1, u64::MAX).unwrap();
    assert_eq!(near.fraction(), Ok(Some(1.)));
    assert!(!near.is_fully_measured());
    assert!(!near.is_verified());
    assert_eq!(near.message(), Ok(ProgressMessage::Percent(99)));
    let full = ScopedProgress::measured(u64::MAX, u64::MAX).unwrap();
    assert!(full.is_fully_measured());
    assert!(!full.is_verified());
    assert!(!ScopedProgress::Verified.is_fully_measured());
    assert!(!ScopedProgress::Unknown.is_fully_measured());
    assert!(!ScopedProgress::Measured { done: 0, total: 0 }.is_fully_measured());
}
