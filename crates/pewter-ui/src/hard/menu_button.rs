// A button that opens a menu. A pop-up menu shows the row that is chosen; a
// pull-down menu keeps its own name and its rows are commands.
//
// Click it and the menu stays open, or press, drag to a row, and let go. From
// the keyboard: Space, Enter or Down opens it, the arrows move, Enter picks and
// Escape closes.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, key};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_accessibility::A11yTree;
use iced_accessibility::accesskit::Action;
use pewter_theme::{Look, metrics};

use super::memory::{Memory, is_press_key};
use super::menu_keys as keys;
use super::menu_list::{MenuList, MenuState, WIDTH};

#[path = "menu_button_draw.rs"]
mod draw;

struct State {
    memory: Memory,
    menu: MenuState,
    menu_id: Id,
    /// One ID for each row, so a screen reader can press a row by ID.
    rows: Vec<Id>,
}

pub struct MenuButton<Message> {
    look: Look,
    name: String,
    items: Vec<String>,
    /// The chosen row of a pop-up menu. A pull-down menu has none.
    chosen: Option<usize>,
    on_pick: fn(usize) -> Message,
}

impl<Message> MenuButton<Message> {
    pub fn new(
        look: &Look,
        name: &str,
        items: &[&str],
        chosen: Option<usize>,
        on_pick: fn(usize) -> Message,
    ) -> Self {
        MenuButton {
            look: look.clone(),
            name: name.to_string(),
            items: items.iter().map(|item| item.to_string()).collect(),
            chosen,
            on_pick,
        }
    }

    /// The words on the button.
    fn shown(&self) -> &str {
        self.chosen
            .and_then(|row| self.items.get(row))
            .unwrap_or(&self.name)
    }

    fn open(&self, state: &mut State, area: Rectangle) {
        state.menu.open(area, self.chosen);
    }

    fn key_press(
        &self,
        state: &mut State,
        pressed: &keyboard::Key,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        if state.menu.anchor.is_some() {
            keys::key_press(&mut state.menu, &self.items, pressed, self.on_pick, shell);
        } else if is_press_key(pressed) || *pressed == keyboard::Key::Named(key::Named::ArrowDown) {
            self.open(state, area);
            shell.capture_event();
            shell.request_redraw();
        }
    }

    fn reader(
        &self,
        state: &mut State,
        target: &Id,
        action: Action,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let State {
            memory, menu, rows, ..
        } = state;
        if keys::reader_press(menu, rows, target, action, self.on_pick, shell) {
            return;
        }
        match action {
            Action::Focus => memory.focused = *target == memory.id,
            Action::Click if *target == memory.id && menu.anchor.is_none() => {
                self.open(state, area);
            }
            _ => return,
        }
        shell.request_redraw();
    }
}

impl<Message> Widget<Message, Theme, Renderer> for MenuButton<Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            memory: Memory::new(),
            menu: MenuState::default(),
            menu_id: Id::unique(),
            rows: self.items.iter().map(|_| Id::unique()).collect(),
        })
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.rows.resize_with(self.items.len(), Id::unique);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fixed(metrics::BUTTON_HEIGHT))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(WIDTH, metrics::BUTTON_HEIGHT))
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let memory = &mut tree.state.downcast_mut::<State>().memory;
        let id = memory.id.clone();
        operation.focusable(Some(&id), layout.bounds(), memory);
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
        let area = layout.bounds();
        if matches!(event, Event::Mouse(_)) {
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.memory.focused = cursor.is_over(area);
                if state.memory.focused {
                    self.open(state, area);
                    shell.capture_event();
                }
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.memory.focused => {
                self.key_press(state, key, area, shell);
            }
            Event::A11y(target, request) => {
                self.reader(state, target, request.action, area, shell);
            }
            _ => {}
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        _: Layout<'b>,
        _: &Renderer,
        _: &Rectangle,
        _: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State>();
        state.menu.anchor?;
        Some(overlay::Element::new(Box::new(MenuList {
            look: &self.look,
            items: &self.items,
            checked: self.chosen,
            state: &mut state.menu,
            on_pick: self.on_pick,
        })))
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let focused = state.memory.focused;
        let hover = cursor.is_over(layout.bounds());
        let states = (focused, hover, state.menu.anchor.is_some());
        draw::button(renderer, &self.look, self.shown(), states, layout.bounds());
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let state = tree.state.downcast_ref::<State>();
        let button = draw::describe(&self.name, self.shown(), state.memory.id.clone(), layout);
        let menu = keys::describe(
            &state.menu,
            &state.menu_id,
            &state.rows,
            &self.items,
            self.chosen,
        );
        A11yTree::join([button, menu].into_iter())
    }
}

impl<'a, Message: 'a> From<MenuButton<Message>> for Element<'a, Message> {
    fn from(button: MenuButton<Message>) -> Self {
        Element::new(button)
    }
}
