// What a control has to remember between redraws. The toolkit rebuilds widgets
// all the time and keeps this for us. pressable.rs and range.rs use it.

use std::time::Instant;

use iced::advanced::widget::{Id, operation};
use iced::keyboard::{self, key};

pub struct Memory {
    /// Stays the same between redraws, so a screen reader can find the control.
    pub id: Id,
    /// The mouse button went down on this control and has not come up.
    pub held: bool,
    /// Keyboard presses go to this control.
    pub focused: bool,
    /// While held: when a stepper should count again.
    pub repeat_at: Option<Instant>,
}

impl Memory {
    pub fn new() -> Memory {
        Memory {
            id: Id::unique(),
            held: false,
            focused: false,
            repeat_at: None,
        }
    }
}

// This is how Tab and Shift+Tab find the control.
impl operation::Focusable for Memory {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

/// Space or Enter. The space bar arrives as a typed character, not a named key.
pub fn is_press_key(pressed: &keyboard::Key) -> bool {
    match pressed {
        keyboard::Key::Named(key::Named::Enter) => true,
        keyboard::Key::Character(typed) => typed.as_str() == " ",
        _ => false,
    }
}
