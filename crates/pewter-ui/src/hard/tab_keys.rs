// Left and Right move along a row of tabs, showing each page as you go. The
// tabs are separate controls, so the row has to find which one has the keyboard
// and hand it to the next. tab_page.rs calls this.
//
// An "operation" is the toolkit's way of visiting every control under a widget
// to ask or change something. Both of the ones here count the tabs in order.

use iced::Rectangle;
use iced::advanced::widget::{Id, Operation, operation::Focusable};
use iced::keyboard::{self, key};

use crate::direction::right_to_left;

/// Finds which tab has the keyboard, and how many there are.
#[derive(Default)]
pub struct Find {
    pub focused: Option<usize>,
    pub count: usize,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.focused = Some(self.count);
        }
        self.count += 1;
    }
}

/// Gives the keyboard to one tab and takes it from the others.
pub struct Give {
    pub to: usize,
    pub count: usize,
}

impl Operation for Give {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if self.count == self.to {
            state.focus();
        } else {
            state.unfocus();
        }
        self.count += 1;
    }
}

/// The tab an arrow key leads to from the focused one. The ends do not wrap.
pub fn next(found: &Find, pressed: &keyboard::Key) -> Option<usize> {
    let at = found.focused?;
    let forward = match pressed {
        keyboard::Key::Named(key::Named::ArrowLeft) => right_to_left(),
        keyboard::Key::Named(key::Named::ArrowRight) => !right_to_left(),
        _ => return None,
    };
    if forward {
        Some(at + 1).filter(|to| *to < found.count)
    } else {
        at.checked_sub(1)
    }
}
