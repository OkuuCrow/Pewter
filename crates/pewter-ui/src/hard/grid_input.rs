// Mouse, keyboard, and screen reader input for the grid.

use iced::advanced::Shell;
use iced::keyboard::{self, key};
use iced::{Event, Rectangle, mouse};
use iced_accessibility::accesskit::Action;

use super::{Cell, Grid, State};

impl<Message> Grid<Message> {
    fn pick(&self, index: usize, shell: &mut Shell<'_, Message>) {
        if self.cells.get(index).is_some_and(Cell::can_be_picked) {
            shell.publish((self.on_pick)(index));
        }
        shell.capture_event();
        shell.request_redraw();
    }

    /// Where an arrow key leads. Without a pick yet, any arrow picks the first.
    fn wanted(&self, pressed: &keyboard::Key) -> Option<usize> {
        let keyboard::Key::Named(named) = pressed else {
            return None;
        };
        let filled = |index: &usize| self.cells.get(*index).is_some_and(Cell::can_be_picked);
        let first = (0..self.cells.len()).find(filled)?;
        let last = (0..self.cells.len()).rev().find(filled)?;
        let at = self.picked.unwrap_or(first);
        let to = match named {
            key::Named::ArrowLeft => at.saturating_sub(1),
            key::Named::ArrowRight => at + 1,
            key::Named::ArrowUp => at.checked_sub(self.columns)?,
            key::Named::ArrowDown => at + self.columns,
            key::Named::Home => first,
            key::Named::End => last,
            _ => return None,
        };
        filled(&to).then_some(to)
    }

    pub(super) fn handle(
        &self,
        state: &mut State,
        event: &Event,
        cursor: mouse::Cursor,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.memory.focused = cursor.is_over(area);
                let hit = cursor.position().and_then(|point| {
                    (0..self.cells.len())
                        .find(|index| self.cell_area(area.position(), *index).contains(point))
                });
                if let Some(index) = hit {
                    self.pick(index, shell);
                }
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.memory.focused => {
                if let Some(index) = self.wanted(key) {
                    self.pick(index, shell);
                }
            }
            Event::A11y(target, request) => {
                let square = state.ids.iter().position(|id| id == target);
                match (request.action, square) {
                    (Action::Focus, _) => {
                        state.memory.focused = *target == state.memory.id || square.is_some();
                        shell.request_redraw();
                    }
                    (Action::Click, Some(index)) => self.pick(index, shell),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
