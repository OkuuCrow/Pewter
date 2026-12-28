// Mouse, keyboard, and screen reader input for the tree list.

use iced::advanced::Shell;
use iced::keyboard::{self, key};
use iced::{Event, Point, Rectangle, mouse};
use iced_accessibility::accesskit::Action;

use super::{State, TreeAsk, TreeList};

/// Width of the strip holding a row's triangle, and of one step of depth.
pub const INDENT: f32 = 16.0;

impl<Message> TreeList<Message> {
    fn ask(&self, what: TreeAsk, shell: &mut Shell<'_, Message>) {
        shell.publish((self.on_ask)(what));
        shell.capture_event();
        shell.request_redraw();
    }

    fn click(&self, point: Point, area: Rectangle, shell: &mut Shell<'_, Message>) {
        let hit = (0..self.rows.len()).find(|index| Self::row_area(area, *index).contains(point));
        let Some((index, row)) = hit.and_then(|index| Some((index, self.rows.get(index)?))) else {
            return;
        };
        let triangle = area.x + f32::from(row.depth) * INDENT;
        let on_triangle = row.open.is_some() && (triangle..triangle + INDENT).contains(&point.x);
        let what = if on_triangle {
            TreeAsk::Toggle(index)
        } else {
            TreeAsk::Pick(index)
        };
        self.ask(what, shell);
    }

    /// What a key asks for, given the picked row.
    fn wanted(&self, pressed: &keyboard::Key) -> Option<TreeAsk> {
        let keyboard::Key::Named(named) = pressed else {
            return None;
        };
        let at = self.picked;
        let last = self.rows.len().checked_sub(1)?;
        let open = self.rows.get(at).and_then(|row| row.open);
        match named {
            key::Named::ArrowUp => Some(TreeAsk::Pick(at.saturating_sub(1))),
            key::Named::ArrowDown => Some(TreeAsk::Pick((at + 1).min(last))),
            key::Named::Home => Some(TreeAsk::Pick(0)),
            key::Named::End => Some(TreeAsk::Pick(last)),
            key::Named::ArrowRight if open == Some(false) => Some(TreeAsk::Toggle(at)),
            key::Named::ArrowLeft if open == Some(true) => Some(TreeAsk::Toggle(at)),
            _ => None,
        }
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
                if let Some(point) = cursor.position() {
                    self.click(point, area, shell);
                }
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.memory.focused => {
                if let Some(what) = self.wanted(key) {
                    self.ask(what, shell);
                }
            }
            Event::A11y(target, request) => {
                let row = state.ids.iter().position(|id| id == target);
                match (request.action, row) {
                    (Action::Focus, _) => {
                        state.memory.focused = *target == state.memory.id || row.is_some();
                        shell.request_redraw();
                    }
                    (Action::Click, Some(index)) => self.ask(TreeAsk::Pick(index), shell),
                    (Action::Expand | Action::Collapse, Some(index)) => {
                        self.ask(TreeAsk::Toggle(index), shell);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
