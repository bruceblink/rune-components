//! Maps validated semantic themes onto Rune Kit Core.
use rune::{Color, TextStyle};
pub use rune_component_contracts::{SemanticPalette, SemanticTheme, ThemeError, ThemeSpec};
use rune_kit_core::{
    ButtonMetrics, FieldMetrics, FocusRingMetrics, Kit, PaletteSeed, ProgressMetrics,
};

pub fn theme_kit(theme: SemanticTheme) -> Result<Kit, ThemeError> {
    theme.validate()?;
    let spec = theme.base;
    let t = theme.palette;
    let color = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b);
    let mut k = Kit::from_palette(PaletteSeed {
        bg: color(spec.canvas),
        fg: color(t.text),
        accent: color(spec.accent),
    });
    k.c.page = color(spec.canvas);
    k.c.bg_base = color(spec.canvas);
    k.c.layer_01 = color(t.surface);
    k.c.bg_button_neutral = color(t.surface);
    k.c.surface_base = color(t.surface);
    k.c.bg_accent = color(spec.accent);
    k.c.bg_icon_button_contrast = color(spec.accent);
    k.c.submit_fg = color(t.on_accent);
    k.c.submit_icon = color(t.on_accent);
    k.c.text_base = color(t.text);
    k.c.std_text = color(t.text);
    k.c.text_strong = color(t.text);
    k.c.text_muted = color(t.muted);
    k.c.text_weak = color(t.muted);
    k.c.icon_base = color(t.text);
    k.c.icon_muted = color(t.muted);
    k.c.border_base = color(t.border);
    k.c.border_weak = color(t.border);
    k.c.border_focus = color(t.focus);
    k.c.border_active = color(spec.accent);
    for (state, rgb) in [
        (&mut k.c.success, t.success),
        (&mut k.c.warning, t.warning),
        (&mut k.c.danger, t.danger),
    ] {
        state.fg = color(rgb);
        state.icon = color(rgb);
        state.border = color(rgb);
    }
    k.radius.md = spec.control_radius;
    k.ty.ui = TextStyle::new(theme.text_size, 400.).lh(theme.text_size * 1.5);
    k.ty.ui_medium = TextStyle::new(theme.text_size, 500.).lh(theme.text_size * 1.5);
    k.ty.ui_compact = k.ty.ui;
    k.ty.text_small = k.ty.ui;
    k.ty.text_small_medium = k.ty.ui_medium;
    let mut sizes = ButtonMetrics::kit(&k);
    sizes.regular.height = spec.button_height;
    sizes.regular.radius = spec.control_radius;
    k.metrics.button = Some(sizes);
    k.metrics.field = Some(FieldMetrics {
        height: theme.field_height,
        large_height: theme.field_height,
        radius: spec.control_radius,
        focus_width: theme.focus_width,
        focus_offset: -theme.focus_width,
        ..FieldMetrics::kit(&k)
    });
    k.metrics.focus_ring = Some(FocusRingMetrics {
        width: theme.focus_width,
        offset: 2.,
    });
    k.metrics.progress = Some(ProgressMetrics {
        height: theme.progress_height,
        ..ProgressMetrics::kit(&k)
    });
    Ok(k)
}
/// Convenience for reference Gallery fixtures. Applications should pass their full validated theme.
pub fn kit(spec: ThemeSpec) -> Kit {
    theme_kit(spec.into()).expect("reference theme must be valid")
}

pub use rune_component_contracts::{
    Density, EffectivePreferences, Spacing, ThemeEnvironment, ThemePreferences,
};

/// Build a Kit from a validated product theme and explicit environment.
/// Rune Kit owns text scaling, touch floors and color contrast algorithms.
pub fn themed_kit(
    theme: SemanticTheme,
    preferences: ThemePreferences,
    environment: ThemeEnvironment,
) -> Result<Kit, ThemeError> {
    let effective = preferences.resolve(environment);
    let mut k = theme_kit(theme)?;
    if effective.density != Density::Reference {
        let (factor, padding) = match effective.density {
            Density::Compact => (0.85, 0.8),
            Density::Comfortable => (1.15, 1.2),
            Density::Reference => unreachable!(),
        };
        let line = k.ty.ui.line_height;
        let regular = (theme.base.button_height * factor).max(line + 10.);
        let mut buttons = ButtonMetrics::kit(&k);
        for (button, height) in [
            (
                &mut buttons.mini,
                (regular - 12.).max(k.ty.small.line_height + 4.),
            ),
            (
                &mut buttons.small,
                (regular - 6.).max(k.ty.small.line_height + 6.),
            ),
            (&mut buttons.regular, regular),
            (&mut buttons.large, regular + 4.),
            (&mut buttons.extra_large, regular + 12.),
        ] {
            button.height = height;
            button.padding_x *= padding;
            button.radius = theme.base.control_radius.min(height / 2.);
        }
        k.metrics.button = Some(buttons);
        let mut field = k.metrics.field.expect("theme_kit supplies field metrics");
        field.height = (field.height * factor).max(line + 12.);
        field.large_height = field.height + 4.;
        field.padding_x = (field.padding_x * padding).max(6.);
        k.metrics.field = Some(field);
        let mut progress = k
            .metrics
            .progress
            .expect("theme_kit supplies progress metrics");
        progress.height *= factor;
        k.metrics.progress = Some(progress);
    }
    if effective.increased_contrast {
        k = k.increased_contrast().legible_text();
        if let Some(shortfall) = k.text_short_of_floor().first() {
            return Err(ThemeError::Contrast(shortfall.name));
        }
        let surfaces = k.text_surfaces();
        // Progress and invalid inputs use the status palette directly, not TextRoles.
        for status in [&mut k.c.success, &mut k.c.warning, &mut k.c.danger] {
            status.fg = rune_kit_core::legible_on_all(status.fg, &surfaces, 7.);
            status.icon = rune_kit_core::legible_on_all(status.icon, &surfaces, 4.5);
            status.border = rune_kit_core::legible_on_all(status.border, &surfaces, 4.5);
        }
        k.c.border_focus = rune_kit_core::legible_on_all(k.c.border_focus, &surfaces, 4.5);
        let mut field = k.metrics.field.expect("field metrics");
        field.focus_width = field.focus_width.max(3.);
        field.focus_offset = -field.focus_width;
        k.metrics.field = Some(field);
        let mut focus = k.metrics.focus_ring.expect("focus metrics");
        focus.width = focus.width.max(3.);
        k.metrics.focus_ring = Some(focus);
    }
    if effective.touch_controls {
        k = k.with_touch_controls(true);
    }
    Ok(k.with_text_scale(effective.text_scale))
}

/// Root view helper: reads host preferences and applies Rune's window-wide motion policy.
/// Call once at the root of a view. Never use a nested component to override host motion.
pub fn view_theme_kit<S: 'static>(
    theme: SemanticTheme,
    preferences: ThemePreferences,
    cx: &mut rune::Cx<S>,
) -> Result<Kit, ThemeError> {
    let environment = ThemeEnvironment {
        text_scale: cx.system_text_scale(),
        increased_contrast: cx.system_increased_contrast(),
        reduced_motion: cx.system_reduced_motion(),
        touch_controls: cx.touch_controls(),
    };
    let kit = themed_kit(theme, preferences, environment)?;
    cx.reduced_motion(preferences.resolve(environment).reduced_motion);
    Ok(kit)
}
