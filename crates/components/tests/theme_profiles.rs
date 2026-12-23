use rune_component_contracts::{roam_theme, sift_theme};
use rune_components::{
    ControlSize, Density, ThemeEnvironment, ThemePreferences, theme_kit, themed_kit,
};
#[test]
fn reference_default_preserves_token_and_metric_values() {
    for spec in [
        sift_theme(false),
        sift_theme(true),
        roam_theme(false),
        roam_theme(true),
    ] {
        let prior = theme_kit(spec.into()).unwrap();
        let next = themed_kit(spec.into(), Default::default(), Default::default()).unwrap();
        assert_eq!(prior.c.page, next.c.page);
        assert_eq!(prior.c.text_muted, next.c.text_muted);
        assert_eq!(prior.ty.ui, next.ty.ui);
        assert_eq!(prior.metrics.button, next.metrics.button);
        assert_eq!(prior.metrics.field, next.metrics.field);
        assert_eq!(prior.metrics.progress, next.metrics.progress);
    }
}
#[test]
fn density_scale_contrast_and_touch_map_to_upstream_metrics() {
    for spec in [
        sift_theme(false),
        sift_theme(true),
        roam_theme(false),
        roam_theme(true),
    ] {
        for density in [Density::Compact, Density::Reference, Density::Comfortable] {
            for large in [false, true] {
                for high in [false, true] {
                    let k = themed_kit(
                        spec.into(),
                        ThemePreferences {
                            density,
                            larger_text: large,
                            increased_contrast: high,
                            reduced_motion: false,
                        },
                        ThemeEnvironment::default(),
                    )
                    .unwrap();
                    let scale = if large { 1.25 } else { 1. };
                    assert_eq!(k.text_scale(), scale);
                    assert_eq!(k.ty.ui.size, 14. * scale);
                    assert_eq!(k.is_increased_contrast(), high);
                    assert_eq!(
                        k.c.bg_accent,
                        rune::Color::srgb_u8(spec.accent[0], spec.accent[1], spec.accent[2])
                    );
                    assert_eq!(
                        k.c.page,
                        rune::Color::srgb_u8(spec.canvas[0], spec.canvas[1], spec.canvas[2])
                    );
                    assert!(k.metrics.field.unwrap().height >= k.ty.ui_compact.line_height);
                    if high {
                        assert!(k.text_short_of_floor().is_empty());
                        assert!(k.metrics.field.unwrap().focus_width >= 3.);
                    }
                    if density != Density::Reference {
                        let sizes = [
                            ControlSize::Mini,
                            ControlSize::Small,
                            ControlSize::Regular,
                            ControlSize::Large,
                            ControlSize::ExtraLarge,
                        ]
                        .map(|s| k.metrics.button.unwrap().get(s).height);
                        assert!(sizes.windows(2).all(|p| p[0] <= p[1]));
                    }
                    let touch = themed_kit(
                        spec.into(),
                        ThemePreferences {
                            density,
                            larger_text: large,
                            increased_contrast: high,
                            reduced_motion: false,
                        },
                        ThemeEnvironment {
                            touch_controls: true,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                    assert!(touch.touch_controls());
                }
            }
        }
    }
}
#[test]
fn invalid_theme_is_not_laundered_by_accessibility_adjustments() {
    let mut theme = rune_components::SemanticTheme::from(sift_theme(false));
    theme.palette.text = theme.palette.surface;
    assert!(
        themed_kit(
            theme,
            ThemePreferences {
                increased_contrast: true,
                ..Default::default()
            },
            Default::default()
        )
        .is_err()
    );
}
