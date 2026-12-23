//! Button state and intent.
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
    pub const fn new(enabled: bool) -> Self {
        Self {
            enabled,
            busy: false,
            toggled: None,
        }
    }
    pub const fn with_busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    pub const fn with_toggle(mut self, toggled: Option<bool>) -> Self {
        self.toggled = toggled;
        self
    }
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
