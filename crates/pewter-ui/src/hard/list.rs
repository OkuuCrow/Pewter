// A list of rows where one is picked. It is a single widget, not one per row,
// because the keyboard moves through it as one thing: Tab reaches the list, and
// the arrow keys, Home and End move the pick.
//
// The app owns which row is picked. The list sends a message asking for another.
// Scrolling is not here yet: the list is as tall as its rows. Drawing and the
// screen reader part are in list_draw.rs.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::keyboard::{self, key};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::A11yTree;
use iced_accessibility::accesskit::Action;
use pewter_theme::{Look, metrics};

use super::memory::Memory;

#[path = "list_draw.rs"]
mod draw;

const WIDTH: f32 = 180.0;
/// Space between the list's outline and its first row.
const EDGE: f32 = 1.0;

/// What the list remembers between redraws.
struct State {
    memory: Memory,
    /// One ID for each row, so a screen reader can pick a row by ID.
    rows: Vec<Id>,
}

pub struct List<'a, Message> {
    look: Look,
    name: String,
    rows: Vec<String>,
    picked: usize,
    on_pick: Option<fn(usize) -> Message>,
    words: Vec<Element<'a, Message>>,
}

/// Where row number `index` is, inside a list at `area`.
fn row_area(area: Rectangle, index: usize) -> Rectangle {
    Rectangle {
        x: area.x + EDGE,
        y: area.y + EDGE + index as f32 * metrics::LIST_ROW,
        width: area.width - EDGE * 2.0,
        height: metrics::LIST_ROW,
    }
}

/// Which row, if any, is at `point`.
fn row_at(area: Rectangle, count: usize, point: Point) -> Option<usize> {
    (0..count).find(|index| row_area(area, *index).contains(point))
}

impl<'a, Message: 'a> List<'a, Message> {
    pub fn new(look: &Look, name: &str, rows: &[&str], picked: usize) -> Self {
        List {
            look: look.clone(),
            name: name.to_string(),
            rows: rows.iter().map(|row| row.to_string()).collect(),
            picked,
            on_pick: None,
            words: draw::words(look, rows, picked),
        }
    }

    /// Sets the message to send when another row is picked.
    pub fn on_pick(mut self, message: fn(usize) -> Message) -> Self {
        self.on_pick = Some(message);
        self
    }

    fn pick(&self, index: usize, shell: &mut Shell<'_, Message>) {
        let Some(message) = self.on_pick else {
            return;
        };
        if index < self.rows.len() && index != self.picked {
            shell.publish(message(index));
        }
        shell.capture_event();
    }

    fn handle_key(&self, pressed: &keyboard::Key, shell: &mut Shell<'_, Message>) {
        let keyboard::Key::Named(named) = pressed else {
            return;
        };
        let last = self.rows.len().saturating_sub(1);
        let wanted = match named {
            key::Named::ArrowUp => self.picked.saturating_sub(1),
            key::Named::ArrowDown => (self.picked + 1).min(last),
            key::Named::Home => 0,
            key::Named::End => last,
            _ => return,
        };
        self.pick(wanted, shell);
    }

    /// A screen reader moving focus, or picking a row.
    fn handle_reader(
        &self,
        state: &mut State,
        target: &Id,
        action: Action,
        shell: &mut Shell<'_, Message>,
    ) {
        let row = state.rows.iter().position(|id| id == target);
        match (action, row) {
            (Action::Focus, _) => {
                state.memory.focused = *target == state.memory.id || row.is_some();
                shell.request_redraw();
            }
            (Action::Click, Some(index)) => self.pick(index, shell),
            _ => {}
        }
    }
}

impl<'a, Message: 'a> Widget<Message, Theme, Renderer> for List<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            memory: Memory::new(),
            rows: Vec::new(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.words.iter().map(Tree::new).collect()
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut self.words);
        // Keep the IDs of rows we already had, and add any new ones.
        let state = tree.state.downcast_mut::<State>();
        state.rows.resize_with(self.rows.len(), Id::unique);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // A brand new list has not been through `diff` yet.
        let state = tree.state.downcast_mut::<State>();
        state.rows.resize_with(self.rows.len(), Id::unique);
        draw::arrange(&mut self.words, &mut tree.children, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_pick.is_some() {
            let memory = &mut tree.state.downcast_mut::<State>().memory;
            let id = memory.id.clone();
            operation.focusable(Some(&id), layout.bounds(), memory);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        if matches!(event, Event::Mouse(_)) {
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let row = cursor
                    .position()
                    .and_then(|point| row_at(layout.bounds(), self.rows.len(), point));
                state.memory.focused = row.is_some() && self.on_pick.is_some();
                if let Some(index) = row {
                    self.pick(index, shell);
                }
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.memory.focused => {
                self.handle_key(key, shell);
            }
            Event::A11y(target, request) => {
                self.handle_reader(state, target, request.action, shell);
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let focused = tree.state.downcast_ref::<State>().memory.focused;
        let rows = (self.picked, self.rows.len());
        let pointer = cursor.position();
        draw::frame(
            renderer,
            &self.look,
            rows,
            focused,
            pointer,
            layout.bounds(),
        );
        for (word, (child, spot)) in self
            .words
            .iter()
            .zip(tree.children.iter().zip(layout.children()))
        {
            word.as_widget()
                .draw(child, renderer, theme, style, spot, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let state = tree.state.downcast_ref::<State>();
        draw::describe(&self.name, &self.rows, self.picked, state, layout.bounds())
    }
}

impl<'a, Message: 'a> From<List<'a, Message>> for Element<'a, Message> {
    fn from(list: List<'a, Message>) -> Self {
        Element::new(list)
    }
}
