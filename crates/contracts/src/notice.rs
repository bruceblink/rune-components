//! Typed feedback semantics; independent of rendering and domain state.

/// Visual severity and meaning. Offline is not necessarily a failure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeTone {
    #[default]
    Info,
    Success,
    Warning,
    Error,
    Offline,
}

/// Announcement policy is independent of color and severity.
/// Use Assertive only for urgent messages requiring immediate attention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeAnnouncement {
    #[default]
    Static,
    Polite,
    Assertive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoticeState {
    pub tone: NoticeTone,
    pub announcement: NoticeAnnouncement,
}

impl NoticeState {
    pub const fn new(tone: NoticeTone, announcement: NoticeAnnouncement) -> Self {
        Self { tone, announcement }
    }
}

/// Missing identity or text cannot produce a valid status surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeError {
    BlankKey,
    BlankMessage,
}

impl core::fmt::Display for NoticeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::BlankKey => "notice key is blank",
            Self::BlankMessage => "notice message is blank",
        })
    }
}
impl std::error::Error for NoticeError {}

pub fn validate_notice(key: &str, message: &str) -> Result<(), NoticeError> {
    if key.trim().is_empty() {
        Err(NoticeError::BlankKey)
    } else if message.trim().is_empty() {
        Err(NoticeError::BlankMessage)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presentation_semantics_and_validation_are_independent() {
        assert_eq!(
            NoticeState::default().announcement,
            NoticeAnnouncement::Static
        );
        assert_eq!(
            NoticeState::new(NoticeTone::Error, NoticeAnnouncement::Polite).announcement,
            NoticeAnnouncement::Polite
        );
        assert_eq!(validate_notice(" ", "Ready"), Err(NoticeError::BlankKey));
        assert_eq!(
            validate_notice("status", "\n\t"),
            Err(NoticeError::BlankMessage)
        );
        assert_eq!(validate_notice("status", "离线 · 本地数据仍可用"), Ok(()));
    }
}
