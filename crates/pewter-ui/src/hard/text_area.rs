// A box for several lines of text.
//
// As with the one line field (text_field.rs), the toolkit's own editor does the
// hard part, and this wraps it to add what it does not tell screen readers: the
// name, the contents, and where the caret is. The app owns the contents.
//
// The screen reader part is in text_area_a11y.rs.

use iced::advanced::text::highlighter::PlainText;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::widget::text_editor::{self, Action as Edit, Content};
use iced::{Border, Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::A11yTree;
use iced_accessibility::accesskit::Action;
use pewter_theme::Look;

use super::paint;
use crate::fonts;

#[path = "text_area_a11y.rs"]
mod a11y;

/// What the toolkit's editor remembers.
type State = text_editor::State<PlainText>;

const WIDTH: f32 = 220.0;

struct Ids {
    area: Id,
    contents: Id,
}

pub struct TextArea<'a, Message> {
    name: String,
    content: &'a Content,
    editor: Element<'a, Message>,
}

fn colors(look: &Look, status: text_editor::Status) -> text_editor::Style {
    let colors = look.colors;
    let focused = matches!(status, text_editor::Status::Focused { .. });
    let edge = if focused {
        colors.accent
    } else if matches!(status, text_editor::Status::Hovered) {
        colors.accent_dark
    } else {
        colors.edge
    };
    text_editor::Style {
        background: paint::color(colors.paper).into(),
        border: Border {
            color: paint::color(edge),
            width: 1.0,
            radius: 0.0.into(),
        },
        placeholder: paint::color(colors.dim),
        value: paint::color(colors.ink),
        selection: paint::color(colors.accent_light),
    }
}

impl<'a, Message: Clone + 'a> TextArea<'a, Message> {
    pub fn new(
        look: &Look,
        name: &str,
        content: &'a Content,
        height: f32,
        on_edit: fn(Edit) -> Message,
    ) -> Self {
        let style = fonts::body(look);
        let look = look.clone();
        let editor = iced::widget::text_editor(content)
            .font(style.font)
            .size(style.size)
            .width(WIDTH)
            .height(height)
            .padding(6)
            .on_action(on_edit)
            .style(move |_theme, status| colors(&look, status));
        TextArea {
            name: name.to_string(),
            content,
            editor: editor.into(),
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for TextArea<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Ids>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Ids {
            area: Id::unique(),
            contents: Id::unique(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.editor)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.editor));
    }

    fn size(&self) -> Size<Length> {
        self.editor.as_widget().size()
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
        self.editor.as_widget_mut().layout(child, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // Not handed on, so that focus is reported under our own ID.
        let id = tree.state.downcast_ref::<Ids>().area.clone();
        if let Some(child) = tree.children.first_mut() {
            let state = child.state.downcast_mut::<State>();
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
        let id = tree.state.downcast_ref::<Ids>().area.clone();
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        // A screen reader moving keyboard focus, here or somewhere else.
        if let Event::A11y(target, request) = event {
            if request.action == Action::Focus {
                let state = child.state.downcast_mut::<State>();
                if *target == id {
                    iced::advanced::widget::operation::Focusable::focus(state);
                } else {
                    state.clear_focus();
                }
                shell.request_redraw();
            }
            return;
        }
        self.editor.as_widget_mut().update(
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
                .editor
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::default(),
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
        if let Some(child) = tree.children.first() {
            self.editor
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let ids = tree.state.downcast_ref::<Ids>();
        a11y::describe(&self.name, self.content, ids, layout.bounds())
    }
}

impl<'a, Message: 'a> From<TextArea<'a, Message>> for Element<'a, Message> {
    fn from(area: TextArea<'a, Message>) -> Self {
        Element::new(area)
    }
}
