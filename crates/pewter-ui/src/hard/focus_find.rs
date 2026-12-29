// Finds whether the control with the keyboard is under a widget, and where it
// is. Scroll views use it to follow the Tab key, and tooltips to appear for
// people who do not use a mouse.

use iced::Rectangle;
use iced::advanced::widget::{Id, Operation, operation::Focusable};

#[derive(Default)]
pub struct Find {
    pub at: Option<Rectangle>,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.at = Some(bounds);
        }
    }
}
