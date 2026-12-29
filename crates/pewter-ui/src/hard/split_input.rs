// What moves the bar of a split view: dragging it, the arrow keys, and a
// screen reader.

use iced::advanced::Shell;
use iced::keyboard::{self, key};
use iced::{Event, Rectangle, mouse};
use iced_accessibility::accesskit::{Action, ActionData};

use super::{BAR, Split};
use crate::direction::{self, right_to_left};
use crate::hard::memory::Memory;

/// How far one press of an arrow moves the bar.
const STEP: f32 = 10.0;

impl<Message> Split<'_, Message> {
    fn move_to(&self, left: f32, shell: &mut Shell<'_, Message>) {
        shell.publish((self.on_move)(left.round()));
        shell.capture_event();
        shell.invalidate_layout();
    }

    pub(super) fn handle(
        &self,
        memory: &mut Memory,
        event: &Event,
        cursor: mouse::Cursor,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        if matches!(event, Event::Mouse(_)) {
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                memory.held = cursor.is_over(self.bar(area));
                memory.focused = memory.held;
                if memory.held {
                    shell.capture_event();
                }
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if memory.held => {
                if let Some(point) = cursor.position() {
                    let across = direction::x(point.x, area);
                    self.move_to(across - area.x - BAR / 2.0, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                memory.held = false;
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if memory.focused => match key
            {
                keyboard::Key::Named(key::Named::ArrowLeft) => {
                    let step = if right_to_left() { STEP } else { -STEP };
                    self.move_to(self.left + step, shell);
                }
                keyboard::Key::Named(key::Named::ArrowRight) => {
                    let step = if right_to_left() { -STEP } else { STEP };
                    self.move_to(self.left + step, shell);
                }
                _ => {}
            },
            Event::A11y(target, request) if request.action == Action::Focus => {
                memory.focused = *target == memory.id;
                shell.request_redraw();
            }
            Event::A11y(target, request) if *target == memory.id => {
                if let Some(ActionData::NumericValue(value)) = request.data {
                    self.move_to(value as f32, shell);
                }
            }
            _ => {}
        }
    }
}
