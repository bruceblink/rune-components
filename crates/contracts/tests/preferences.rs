use rune_component_contracts::{Density, ThemeEnvironment, ThemePreferences};

#[test]
fn preferences_never_disable_system_accessibility() {
    for high in [false, true] {
        for reduce in [false, true] {
            for large in [false, true] {
                let p = ThemePreferences {
                    larger_text: large,
                    increased_contrast: high,
                    reduced_motion: reduce,
                    density: Density::Compact,
                };
                let effective = p.resolve(ThemeEnvironment {
                    text_scale: 1.75,
                    increased_contrast: true,
                    reduced_motion: true,
                    touch_controls: true,
                });
                assert!(
                    effective.increased_contrast
                        && effective.reduced_motion
                        && effective.touch_controls
                );
                assert_eq!(effective.text_scale, 1.75);
                assert_eq!(effective.density, Density::Compact);
            }
        }
    }
}
#[test]
fn explicit_scale_is_a_floor_and_invalid_host_values_fall_back() {
    for value in [f32::NAN, f32::INFINITY, -1., 0., 1., 1.1] {
        let env = ThemeEnvironment {
            text_scale: value,
            ..Default::default()
        };
        assert_eq!(
            ThemePreferences {
                larger_text: true,
                ..Default::default()
            }
            .resolve(env)
            .text_scale,
            1.25
        );
    }
    assert_eq!(
        ThemePreferences::default()
            .resolve(ThemeEnvironment::default())
            .text_scale,
        1.
    );
    assert_eq!(
        ThemePreferences::default()
            .resolve(ThemeEnvironment {
                text_scale: 0.75,
                ..Default::default()
            })
            .text_scale,
        0.75
    );
}
#[test]
fn density_spacing_is_ordered_and_reference_compatible() {
    let compact = Density::Compact.spacing();
    let reference = Density::Reference.spacing();
    let comfortable = Density::Comfortable.spacing();
    assert_eq!(reference.normal, 12.);
    assert!(compact.normal < reference.normal && reference.normal < comfortable.normal);
    for s in [compact, reference, comfortable] {
        assert!(s.tight > 0. && s.tight < s.normal && s.normal < s.relaxed);
    }
}
