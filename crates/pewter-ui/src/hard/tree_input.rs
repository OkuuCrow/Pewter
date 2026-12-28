// Mouse, keyboard, and screen reader input for the tree list.

use iced::advanced::Shell;
use iced::keyboard::{self, key};
use iced::{Event, Point, Rectangle, mouse};
use iced_accessibility::accesskit::Action;

use super::{State, TreeAsk, TreeList};
use crate::direction::{self, right_to_left};

/// Width of the strip holding a row's triangle, and of one step of depth.
pub const INDENT: f32 = 16.0;

impl<Message> TreeList<Message> {
    fn ask(&self, what: TreeAsk, shell: &mut Shell<'_, Message>) {
        shell.publish((self.on_ask)(what));
        shell.capture_event();
        shell.request_redraw();
    }

    fn click(&self, point: Point, area: Rectangle, shell: &mut Shell<'_, Message>) {
        let hit = (0..self.rows.len()).find(|index| self.row_area(area, *index).contains(point));
        let Some((index, row)) = hit.and_then(|index| Some((index, self.rows.get(index)?))) else {
            return;
        };
        let triangle = area.x + f32::from(row.depth) * INDENT;
        let across = direction::x(point.x, area);
        let on_triangle = row.open.is_some() && (triangle..triangle + INDENT).contains(&across);
        let what = if on_triangle {
            TreeAsk::Toggle(index)
        } else {
            TreeAsk::Pick(index)
        };
        self.ask(what, shell);
    }

    /// A press on a heading, or on the edge between two.
    fn heading_press(
        &self,
        state: &mut State,
        point: Point,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        state.resizing = self.columns.edge_at(area, point);
        if state.resizing.is_some() {
            shell.capture_event();
            return;
        }
        let headings = 0..self.columns.list.len();
        if let Some(index) = headings
            .into_iter()
            .find(|index| self.columns.heading(area, *index).contains(point))
        {
            self.ask(self.columns.sort_by(index), shell);
        }
    }

    fn drag_edge(
        &self,
        state: &State,
        point: Point,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(index) = state.resizing else {
            return;
        };
        let heading = self.columns.heading(area, index);
        let width = if right_to_left() {
            heading.x + heading.width - point.x
        } else {
            point.x - heading.x
        };
        self.ask(self.columns.resize(index, width), shell);
    }

    /// What a key asks for, given the picked row.
    fn wanted(&self, pressed: &keyboard::Key) -> Option<TreeAsk> {
        let keyboard::Key::Named(named) = pressed else {
            return None;
        };
        let at = self.picked;
        let last = self.rows.len().checked_sub(1)?;
        let open = self.rows.get(at).and_then(|row| row.open);
        // The key pointing the way the words read opens a folder.
        let (opens, closes) = if right_to_left() {
            (key::Named::ArrowLeft, key::Named::ArrowRight)
        } else {
            (key::Named::ArrowRight, key::Named::ArrowLeft)
        };
        match *named {
            key::Named::ArrowUp => Some(TreeAsk::Pick(at.saturating_sub(1))),
            key::Named::ArrowDown => Some(TreeAsk::Pick((at + 1).min(last))),
            key::Named::Home => Some(TreeAsk::Pick(0)),
            key::Named::End => Some(TreeAsk::Pick(last)),
            key if key == opens && open == Some(false) => Some(TreeAsk::Toggle(at)),
            key if key == closes && open == Some(true) => Some(TreeAsk::Toggle(at)),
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
                if let Some(point) = cursor.position().filter(|point| area.contains(*point)) {
                    self.heading_press(state, point, area, shell);
                    self.click(point, area, shell);
                }
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(point) = cursor.position() {
                    self.drag_edge(state, point, area, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.resizing = None;
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if state.memory.focused =>
            {
                let ask = self.columns.key_press(key, *modifiers);
                // Ctrl is for the columns; without it the keys move about.
                let ask =
                    ask.or_else(|| (!modifiers.control()).then(|| self.wanted(key)).flatten());
                if let Some(what) = ask {
                    self.ask(what, shell);
                }
            }
            Event::A11y(target, request) => {
                let heading = state.heading_ids.iter().position(|id| id == target);
                if let (Action::Click, Some(index)) = (request.action, heading) {
                    self.ask(self.columns.sort_by(index), shell);
                }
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
