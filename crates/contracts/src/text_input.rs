//! Host-owned editor interaction state.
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
    pub const fn new(mode: EditMode) -> Self {
        Self {
            mode,
            invalid: false,
            required: false,
        }
    }
    pub const fn with_validation(mut self, invalid: bool, required: bool) -> Self {
        self.invalid = invalid;
        self.required = required;
        self
    }
    pub fn editable(self) -> bool {
        self.mode == EditMode::Editable
    }
    pub fn focusable(self) -> bool {
        self.mode != EditMode::Disabled
    }
}
