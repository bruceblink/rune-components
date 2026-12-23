//! Progress state and exact completion semantics.
use crate::Locale;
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
    /// Construct a valid measurement without changing the meaning of Verified.
    pub fn measured(done: u64, total: u64) -> Result<Self, ProgressError> {
        let state = Self::Measured { done, total };
        state.fraction()?;
        Ok(state)
    }
    /// Exact integer completion of measured work; does not imply domain verification.
    pub const fn is_fully_measured(self) -> bool {
        matches!(self, Self::Measured { done, total } if total != 0 && done == total)
    }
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
