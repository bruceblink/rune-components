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
