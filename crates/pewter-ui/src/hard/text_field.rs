// A one line text field, for plain text, passwords and searching.
//
// Editing text is very hard to get right (selection, clipboard, input methods
// for Chinese and Japanese), so the toolkit's own text field does it. That one
// tells screen readers nothing, so this widget wraps it and adds what is
// missing: the name, the contents, and where the caret is. (AccessKit's Linux
// side cannot yet let a reader edit text; people type as usual.) Looks are in text_field_style.rs and the screen reader part is in
// text_field_a11y.rs.
//
// Like group_box.rs, a wrapper must hand everything on to what it wraps.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer, text};
use iced::widget::text_input;
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_accessibility::A11yTree;
use iced_accessibility::accesskit::Action;
use pewter_theme::Look;

#[path = "text_field_a11y.rs"]
mod a11y;
#[path = "text_field_style.rs"]
mod style;

/// What the toolkit's field remembers: focus, caret and selection.
type State = text_input::State<<Renderer as text::Renderer>::Paragraph>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Text,
    /// Shows dots, and never tells a screen reader what was typed.
    Password,
    Search,
}

/// IDs that stay the same between redraws.
struct Ids {
    field: Id,
    /// The screen reader sees the contents as a child of the field.
    contents: Id,
}

/// What an app sets up. It becomes a widget when turned into an element.
pub struct TextField<Message> {
    look: Look,
    purpose: Purpose,
    name: String,
    value: String,
    placeholder: String,
    on_input: Option<fn(String) -> Message>,
    on_submit: Option<Message>,
}

impl<Message: Clone> TextField<Message> {
    pub fn new(look: &Look, purpose: Purpose, name: &str, value: &str) -> Self {
        TextField {
            look: look.clone(),
            purpose,
            name: name.to_string(),
            value: value.to_string(),
            placeholder: String::new(),
            on_input: None,
            on_submit: None,
        }
    }

    /// Sets the message to send when the text changes. Without this the field
    /// is disabled.
    pub fn on_input(mut self, message: fn(String) -> Message) -> Self {
        self.on_input = Some(message);
        self
    }

    /// Sets the message to send when Enter is pressed.
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Gray words shown while the field is empty.
    pub fn placeholder(mut self, words: &str) -> Self {
        self.placeholder = words.to_string();
        self
    }
}

struct Wrapper<'a, Message> {
    field: TextField<Message>,
    input: Element<'a, Message>,
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Wrapper<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Ids>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Ids {
            field: Id::unique(),
            contents: Id::unique(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.input)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.input));
    }

    fn size(&self) -> Size<Length> {
        self.input.as_widget().size()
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
        self.input.as_widget_mut().layout(child, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // Not handed on, so that focus is reported under our own ID.
        let id = tree.state.downcast_ref::<Ids>().field.clone();
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        if self.field.on_input.is_some() {
            let state = child.state.downcast_mut::<State>();
            operation.text_input(Some(&id), layout.bounds(), state);
            operation.focusable(Some(&id), layout.bounds(), state);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let id = tree.state.downcast_ref::<Ids>().field.clone();
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        // A screen reader moving keyboard focus, here or somewhere else.
        if let Event::A11y(target, request) = event {
            if request.action == Action::Focus && self.field.on_input.is_some() {
                let state = child.state.downcast_mut::<State>();
                if *target == id {
                    state.focus();
                } else {
                    state.unfocus();
                }
                shell.request_redraw();
            }
            return;
        }
        self.input.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .input
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::default(),
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        self.input
            .as_widget_mut()
            .overlay(child, layout, renderer, viewport, translation)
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
        if let Some(child) = tree.children.first() {
            self.input
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let ids = tree.state.downcast_ref::<Ids>();
        let Some(child) = tree.children.first() else {
            return A11yTree::default();
        };
        a11y::describe(
            &self.field,
            ids,
            child.state.downcast_ref::<State>(),
            layout.bounds(),
        )
    }
}

impl<'a, Message: Clone + 'a> From<TextField<Message>> for Element<'a, Message> {
    fn from(field: TextField<Message>) -> Self {
        let input = style::input(&field);
        Element::new(Wrapper { field, input })
    }
}
