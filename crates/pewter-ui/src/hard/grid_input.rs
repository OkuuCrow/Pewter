// Mouse, keyboard, and screen reader input for the grid.

use iced::advanced::Shell;
use iced::keyboard::{self, key};
use iced::{Event, Point, Rectangle, mouse};
use iced_accessibility::accesskit::Action;

use super::{Cell, Choice, Drag, Grid, State};
use crate::direction::right_to_left;
use crate::hard::paint;

/// How far the mouse must move before a press becomes a drag.
const SLOP: f32 = 4.0;

/// The box with these two points as opposite corners.
pub fn between(from: Point, to: Point) -> Rectangle {
    Rectangle {
        x: from.x.min(to.x),
        y: from.y.min(to.y),
        width: (from.x - to.x).abs(),
        height: (from.y - to.y).abs(),
    }
}

impl<Message> Grid<Message> {
    fn pick(&self, index: usize, shell: &mut Shell<'_, Message>) {
        if self.cells.get(index).is_some_and(Cell::can_be_picked) {
            shell.publish(match &self.choice {
                Choice::One { on_pick, .. } => on_pick(index),
                Choice::Many { on_pick, .. } => on_pick(vec![index]),
            });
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
        let at = self.current().unwrap_or(first);
        let to = match named {
            key::Named::ArrowLeft if right_to_left() => at + 1,
            key::Named::ArrowRight if right_to_left() => at.saturating_sub(1),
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

    /// The part of a square that counts as being on it. When many can be
    /// picked there is room around each icon to start a selection box.
    fn target(&self, origin: Point, index: usize) -> Rectangle {
        let area = self.cell_area(origin, index);
        match self.choice {
            Choice::One { .. } => area,
            Choice::Many { .. } => paint::shrink(area, 6.0),
        }
    }

    fn press(
        &self,
        state: &mut State,
        point: Point,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let hit = (0..self.cells.len())
            .find(|index| self.target(area.position(), *index).contains(point));
        match (&self.choice, hit) {
            (Choice::One { .. }, Some(index)) => self.pick(index, shell),
            (Choice::One { .. }, None) => {}
            (Choice::Many { .. }, Some(index)) => {
                // Pressing one of several picked keeps them all, to carry.
                if !self.is_picked(index) {
                    self.pick(index, shell);
                }
                state.drag = Some(Drag::Carry {
                    from: point,
                    to: point,
                });
                shell.capture_event();
            }
            (Choice::Many { on_pick, .. }, None) => {
                state.drag = Some(Drag::Band {
                    from: point,
                    to: point,
                });
                shell.publish(on_pick(Vec::new()));
                shell.capture_event();
            }
        }
    }

    fn drag(
        &self,
        state: &mut State,
        point: Point,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        match &mut state.drag {
            Some(Drag::Carry { to, .. }) => *to = point,
            Some(Drag::Band { from, to }) => {
                *to = point;
                let band = between(*from, point);
                let inside = (0..self.cells.len())
                    .filter(|index| self.target(area.position(), *index).intersects(&band))
                    .collect();
                if let Choice::Many { on_pick, .. } = &self.choice {
                    shell.publish(on_pick(inside));
                }
            }
            None => return,
        }
        shell.capture_event();
        shell.request_redraw();
    }

    fn mouse(
        &self,
        state: &mut State,
        event: &mouse::Event,
        cursor: mouse::Cursor,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                state.memory.focused = cursor.is_over(area);
                if let Some(point) = cursor.position().filter(|point| area.contains(*point)) {
                    self.press(state, point, area, shell);
                }
                shell.request_redraw();
            }
            mouse::Event::CursorMoved { .. } => {
                if let Some(point) = cursor.position() {
                    self.drag(state, point, area, shell);
                }
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) if state.drag.is_some() => {
                self.drop_here(state, area, shell);
                state.drag = None;
                shell.request_redraw();
            }
            _ => {}
        }
    }

    /// A press that never became a drag is a click: pick just that square.
    fn drop_here(&self, state: &State, area: Rectangle, shell: &mut Shell<'_, Message>) {
        let Some(Drag::Carry { from, .. }) = state.drag else {
            return;
        };
        if Self::carried(state).is_some() {
            return;
        }
        let hit =
            (0..self.cells.len()).find(|index| self.target(area.position(), *index).contains(from));
        if let Some(index) = hit {
            self.pick(index, shell);
        }
    }

    /// How far the picked squares are being carried, once it counts as a drag.
    pub(super) fn carried(state: &State) -> Option<Point> {
        let Some(Drag::Carry { from, to }) = state.drag else {
            return None;
        };
        let moved = Point::new(to.x - from.x, to.y - from.y);
        (moved.x.abs().max(moved.y.abs()) > SLOP).then_some(moved)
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
            Event::Mouse(mouse_event) => self.mouse(state, mouse_event, cursor, area, shell),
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
