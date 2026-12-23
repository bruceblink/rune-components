//! Presentation preferences; no platform reads or UI dependencies.

/// Reference preserves G3.1 geometry. Compact and Comfortable are opt-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    #[default]
    Reference,
    Compact,
    Comfortable,
}

/// Logical points for application layout; not a second Rune layout engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    pub tight: f32,
    pub normal: f32,
    pub relaxed: f32,
}
impl Density {
    pub const fn spacing(self) -> Spacing {
        match self {
            Self::Reference => Spacing {
                tight: 6.,
                normal: 12.,
                relaxed: 16.,
            },
            Self::Compact => Spacing {
                tight: 4.,
                normal: 8.,
                relaxed: 12.,
            },
            Self::Comfortable => Spacing {
                tight: 8.,
                normal: 16.,
                relaxed: 24.,
            },
        }
    }
}

/// Explicit opt-ins can strengthen, but never disable, host accessibility preferences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThemePreferences {
    pub density: Density,
    pub larger_text: bool,
    pub increased_contrast: bool,
    pub reduced_motion: bool,
}

/// Snapshot supplied by the host (or by a deterministic Gallery scenario).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeEnvironment {
    pub text_scale: f32,
    pub increased_contrast: bool,
    pub reduced_motion: bool,
    pub touch_controls: bool,
}
impl Default for ThemeEnvironment {
    fn default() -> Self {
        Self {
            text_scale: 1.,
            increased_contrast: false,
            reduced_motion: false,
            touch_controls: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectivePreferences {
    pub density: Density,
    pub text_scale: f32,
    pub increased_contrast: bool,
    pub reduced_motion: bool,
    pub touch_controls: bool,
}
impl ThemePreferences {
    /// Finite positive system scales are passed to Rune Kit, which owns the supported range.
    /// Explicit larger text means at least 125%, not a multiplier of system settings.
    pub fn resolve(self, env: ThemeEnvironment) -> EffectivePreferences {
        let system_scale = if env.text_scale.is_finite() && env.text_scale > 0. {
            env.text_scale
        } else {
            1.
        };
        EffectivePreferences {
            density: self.density,
            text_scale: if self.larger_text {
                system_scale.max(1.25)
            } else {
                system_scale
            },
            increased_contrast: self.increased_contrast || env.increased_contrast,
            reduced_motion: self.reduced_motion || env.reduced_motion,
            touch_controls: env.touch_controls,
        }
    }
}
