// One widget for everything you can click: push buttons, default buttons,
// toggles, checkboxes, and radios. They share the hard parts, so those are
// written once:
//
// - Mouse: a click counts only if the button is released over the control.
// - Keyboard: Tab moves focus here; Space or Enter presses.
// - Screen readers: the control describes itself (name, role, state) and can be
//   pressed by the reader.
//
// The toolkit throws widgets away and rebuilds them often. Anything that must
// survive (is it held down? focused? what is its ID?) is kept in `Memory`, which
// the toolkit stores for us between rebuilds. If the ID were stored in the
// widget instead, a screen reader's "press" would miss.
//
// Drawing is in pressable_draw.rs.

use iced::advanced::widget::{Id, Operation, Tree, operation, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::keyboard::{self, key};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::A11yTree;
use iced_accessibility::accesskit::Action;
use pewter_theme::Look;

#[path = "pressable_a11y.rs"]
mod a11y;
#[path = "pressable_draw.rs"]
mod draw;

/// Whether a checkbox is off, on, or partly on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Off,
    On,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Button,
    DefaultButton,
    Toggle(bool),
    Checkbox(Check),
    Radio(bool),
}

/// Forces a control to look a certain way. Only the gallery and picture tests
/// use this, to show states that normally need a mouse or keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preview {
    Hover,
    Pressed,
    Focused,
}

struct Memory {
    id: Id,
    held: bool,
    focused: bool,
}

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

pub struct Pressable<'a, Message> {
    look: Look,
    kind: Kind,
    name: String,
    on_press: Option<Message>,
    preview: Option<Preview>,
    words: Element<'a, Message>,
}

impl<'a, Message: 'a> Pressable<'a, Message> {
    pub fn new(look: &Look, kind: Kind, name: &str) -> Pressable<'a, Message> {
        Pressable {
            look: look.clone(),
            kind,
            name: name.to_string(),
            on_press: None,
            preview: None,
            words: draw::words(look, kind, name, false),
        }
    }

    /// Sets the message to send when pressed. Without this it is disabled.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self.words = draw::words(&self.look, self.kind, &self.name, true);
        self
    }

    pub fn preview(mut self, preview: Preview) -> Self {
        self.preview = Some(preview);
        self
    }
}

impl<Message: Clone> Pressable<'_, Message> {
    fn press(&self, shell: &mut Shell<'_, Message>) {
        if let Some(message) = &self.on_press {
            shell.publish(message.clone());
            shell.capture_event();
        }
    }

    fn handle_mouse(
        &self,
        memory: &mut Memory,
        event: &mouse::Event,
        over: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                memory.held = over && self.on_press.is_some();
                memory.focused = false;
                if memory.held {
                    shell.capture_event();
                }
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                if memory.held && over {
                    self.press(shell);
                }
                memory.held = false;
            }
            _ => {}
        }
        shell.request_redraw();
    }

    fn handle_key(&self, memory: &Memory, pressed: &keyboard::Key, shell: &mut Shell<'_, Message>) {
        // The space bar arrives as a typed character, not as a named key.
        let is_press_key = match pressed {
            keyboard::Key::Named(key::Named::Enter) => true,
            keyboard::Key::Character(typed) => typed.as_str() == " ",
            _ => false,
        };
        if memory.focused && is_press_key {
            self.press(shell);
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Pressable<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Memory>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Memory {
            id: Id::unique(),
            held: false,
            focused: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.words)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.words));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let words = self
            .words
            .as_widget_mut()
            .layout(child, renderer, &limits.loose());
        draw::arrange(self.kind, words)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_press.is_some() {
            let memory = tree.state.downcast_mut::<Memory>();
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
        let memory = tree.state.downcast_mut::<Memory>();
        match event {
            Event::Mouse(mouse_event) => {
                let over = cursor.is_over(layout.bounds());
                self.handle_mouse(memory, mouse_event, over, shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                self.handle_key(memory, key, shell);
            }
            // A screen reader pressing this control.
            Event::A11y(target, request)
                if *target == memory.id && request.action == Action::Click =>
            {
                self.press(shell);
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.on_press.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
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
        let memory = tree.state.downcast_ref::<Memory>();
        let over = cursor.is_over(layout.bounds()) && self.on_press.is_some();
        let shown = draw::Shown {
            hover: over || self.preview == Some(Preview::Hover),
            pressed: (over && memory.held) || self.preview == Some(Preview::Pressed),
            focused: memory.focused || self.preview == Some(Preview::Focused),
            enabled: self.on_press.is_some(),
        };
        draw::control(renderer, &self.look, self.kind, shown, layout.bounds());

        if let (Some(child), Some(words)) = (tree.children.first(), layout.children().next()) {
            self.words
                .as_widget()
                .draw(child, renderer, theme, style, words, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let memory = tree.state.downcast_ref::<Memory>();
        let enabled = self.on_press.is_some();
        a11y::describe(&memory.id, self.kind, &self.name, enabled, layout.bounds())
    }
}

impl<'a, Message: Clone + 'a> From<Pressable<'a, Message>> for Element<'a, Message> {
    fn from(control: Pressable<'a, Message>) -> Self {
        Element::new(control)
    }
}
