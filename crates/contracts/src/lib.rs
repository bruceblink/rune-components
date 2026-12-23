//! Independent experiment; no application or Rune runtime dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Primary,
    Secondary,
    Destructive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonState {
    pub enabled: bool,
    pub busy: bool,
    pub toggled: Option<bool>,
}
impl ButtonState {
    pub fn accepts_activation(self) -> bool {
        self.enabled && !self.busy
    }
    pub fn dispatch(self, action: impl FnOnce()) -> bool {
        if !self.accepts_activation() {
            return false;
        }
        action();
        true
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditMode {
    Editable,
    ReadOnly,
    Disabled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputState {
    pub mode: EditMode,
    pub invalid: bool,
    pub required: bool,
}
impl InputState {
    pub fn editable(self) -> bool {
        self.mode == EditMode::Editable
    }
    pub fn focusable(self) -> bool {
        self.mode != EditMode::Disabled
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressState {
    Unknown,
    Measured { done: u64, total: u64 },
    Verified,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressError {
    ZeroTotal,
    Excess,
}
impl ProgressState {
    pub fn fraction(self) -> Result<Option<f32>, ProgressError> {
        match self {
            Self::Unknown => Ok(None),
            Self::Verified => Ok(Some(1.0)),
            Self::Measured { total: 0, .. } => Err(ProgressError::ZeroTotal),
            Self::Measured { done, total } if done > total => Err(ProgressError::Excess),
            Self::Measured { done, total } => Ok(Some((done as f64 / total as f64) as f32)),
        }
    }
    pub fn is_verified(self) -> bool {
        self == Self::Verified
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeSpec {
    pub dark: bool,
    pub canvas: [u8; 3],
    pub accent: [u8; 3],
    pub button_height: f32,
    pub control_radius: f32,
}
// RoamSend values sourced from PR #9 for canvas/accent only.
// Other values in these fixtures are experimental, not approved visual baselines.
pub fn roam_theme(dark: bool) -> ThemeSpec {
    ThemeSpec {
        dark,
        canvas: if dark { [13, 17, 23] } else { [242, 247, 245] },
        accent: if dark { [131, 226, 191] } else { [8, 123, 86] },
        button_height: 44.,
        control_radius: 8.,
    }
}
pub fn sift_theme(dark: bool) -> ThemeSpec {
    ThemeSpec {
        dark,
        canvas: if dark { [19, 24, 32] } else { [250, 250, 250] },
        accent: if dark {
            [100, 163, 235]
        } else {
            [47, 110, 184]
        },
        button_height: 44.,
        control_radius: 8.,
    }
}

/// Product-owned palette inputs; exact branding is deliberately not shared.
#[derive(Clone, Copy, Debug)]
pub struct SemanticPalette {
    pub surface: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub border: [u8; 3],
    pub focus: [u8; 3],
    pub on_accent: [u8; 3],
    pub success: [u8; 3],
    pub warning: [u8; 3],
    pub danger: [u8; 3],
}
impl ThemeSpec {
    pub fn semantics(self) -> SemanticPalette {
        if self.dark {
            SemanticPalette {
                surface: [33, 40, 48],
                text: [239, 242, 246],
                muted: [168, 179, 190],
                border: [99, 115, 132],
                focus: [153, 202, 255],
                on_accent: [10, 20, 30],
                success: [131, 226, 191],
                warning: [255, 212, 128],
                danger: [255, 150, 150],
            }
        } else {
            SemanticPalette {
                surface: [255, 255, 255],
                text: [25, 32, 40],
                muted: [75, 88, 103],
                border: [107, 119, 132],
                focus: [30, 91, 180],
                on_accent: [255, 255, 255],
                success: [8, 110, 75],
                warning: [125, 80, 0],
                danger: [160, 32, 35],
            }
        }
    }
}

/// Full semantic theme owned by the application. Values are opaque sRGB; dimensions are points.
#[derive(Clone, Copy, Debug)]
pub struct SemanticTheme {
    pub base: ThemeSpec,
    pub palette: SemanticPalette,
    pub offline: [u8; 3],
    pub field_height: f32,
    pub text_size: f32,
    pub focus_width: f32,
    pub progress_height: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeError {
    Geometry,
    Contrast(&'static str),
}
impl From<ThemeSpec> for SemanticTheme {
    fn from(base: ThemeSpec) -> Self {
        let mut palette = base.semantics();
        // Choose the higher-contrast foreground for the supplied opaque accent.
        palette.on_accent = if contrast(base.accent, [255; 3]) >= contrast(base.accent, [0; 3]) {
            [255; 3]
        } else {
            [0; 3]
        };
        Self {
            base,
            offline: palette.muted,
            palette,
            field_height: 36.,
            text_size: 14.,
            focus_width: 2.,
            progress_height: 8.,
        }
    }
}
/// WCAG relative luminance contrast ratio, for opaque sRGB tokens only.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    fn luminance(rgb: [u8; 3]) -> f64 {
        let [r, g, b] = rgb.map(|v| {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
impl SemanticTheme {
    /// Validate critical opaque token pairs; not a substitute for pixel/OS contrast testing.
    pub fn validate(self) -> Result<(), ThemeError> {
        let b = self.base;
        let p = self.palette;
        if ![
            b.button_height,
            self.field_height,
            self.text_size,
            self.focus_width,
            self.progress_height,
        ]
        .iter()
        .all(|n| n.is_finite() && *n > 0.)
            || !b.control_radius.is_finite()
            || b.control_radius < 0.
            || b.button_height < self.text_size * 1.5
            || self.field_height < self.text_size * 1.5
        {
            return Err(ThemeError::Geometry);
        }
        for (name, fg, bg, min) in [
            ("text/canvas", p.text, b.canvas, 4.5),
            ("text/surface", p.text, p.surface, 4.5),
            ("muted/canvas", p.muted, b.canvas, 4.5),
            ("muted/surface", p.muted, p.surface, 4.5),
            ("on-accent/accent", p.on_accent, b.accent, 4.5),
            ("focus/canvas", p.focus, b.canvas, 3.),
            ("focus/surface", p.focus, p.surface, 3.),
            ("border/surface", p.border, p.surface, 3.),
            ("danger/surface", p.danger, p.surface, 4.5),
            ("success/surface", p.success, p.surface, 4.5),
            ("warning/surface", p.warning, p.surface, 4.5),
            ("offline/canvas", self.offline, b.canvas, 4.5),
            ("accent/surface", b.accent, p.surface, 3.),
        ] {
            if contrast(fg, bg) < min {
                return Err(ThemeError::Contrast(name));
            }
        }
        Ok(())
    }
}
/// Explicit supported component message catalog. Product locale negotiation belongs to Rune i18n.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    #[default]
    En,
    ZhHans,
    ZhHant,
    Ja,
}
impl Locale {
    pub const ALL: [Self; 4] = [Self::En, Self::ZhHans, Self::ZhHant, Self::Ja];
    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
            Self::Ja => "ja",
        }
    }
    /// Exact canonical catalog selection only. Use Rune's locale negotiation before this API.
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|locale| locale.tag().eq_ignore_ascii_case(tag))
    }
}
/// A validated, locale-independent progress message. A measured full transfer is not Verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressMessage {
    Unknown,
    Counts { done: u64, total: u64 },
    Percent(u8),
    AwaitingVerification,
    Verified,
}
impl ProgressState {
    /// Classify from validated state rather than from a rounded float or caller-owned label.
    pub fn message(self) -> Result<ProgressMessage, ProgressError> {
        self.fraction()?;
        Ok(match self {
            Self::Unknown => ProgressMessage::Unknown,
            Self::Measured { done, total } if done == total => {
                ProgressMessage::AwaitingVerification
            }
            Self::Measured { done, total } if total > 999_999 => {
                ProgressMessage::Percent((u128::from(done) * 100 / u128::from(total)) as u8)
            }
            Self::Measured { done, total } => ProgressMessage::Counts { done, total },
            Self::Verified => ProgressMessage::Verified,
        })
    }
    /// State-derived localized component copy. ASCII counts/percent are intentional in these four catalogs.
    pub fn value_text_for(self, locale: Locale) -> Result<String, ProgressError> {
        Ok(match self.message()? {
            ProgressMessage::Unknown => match locale {
                Locale::En => "Waiting",
                Locale::ZhHans => "等待进度",
                Locale::ZhHant => "等待進度",
                Locale::Ja => "待機中",
            }
            .into(),
            ProgressMessage::AwaitingVerification => match locale {
                Locale::En => "Awaiting verification",
                Locale::ZhHans => "等待验证",
                Locale::ZhHant => "等待驗證",
                Locale::Ja => "検証待ち",
            }
            .into(),
            ProgressMessage::Verified => match locale {
                Locale::En => "Verified",
                Locale::ZhHans => "已验证",
                Locale::ZhHant => "已驗證",
                Locale::Ja => "検証済み",
            }
            .into(),
            ProgressMessage::Counts { done, total } => format!("{done} / {total}"),
            ProgressMessage::Percent(percent) => format!("{percent}%"),
        })
    }
    /// Backward-compatible English reference copy.
    pub fn value_text(self) -> Result<String, ProgressError> {
        self.value_text_for(Locale::En)
    }
}
impl std::fmt::Display for ProgressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroTotal => f.write_str("measured progress requires a nonzero total"),
            Self::Excess => f.write_str("measured progress exceeds total"),
        }
    }
}
impl std::error::Error for ProgressError {}
impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Geometry => f.write_str("invalid component geometry"),
            Self::Contrast(role) => write!(f, "insufficient contrast: {role}"),
        }
    }
}
impl std::error::Error for ThemeError {}
