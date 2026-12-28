// Plain text that a screen reader can read. The toolkit's own text is only
// pixels to a screen reader, so this wraps it and adds a "label" node with the
// words.

use iced::advanced::widget::{Id, Tree, tree};
use iced::advanced::{Layout, Widget, layout, renderer};
use iced::widget::text;
use iced::{Element, Length, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::accesskit::{Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::paint;
use crate::fonts;

pub struct Label<'a, Message> {
    words: String,
    text: Element<'a, Message>,
}

impl<'a, Message: 'a> Label<'a, Message> {
    pub fn new(look: &Look, words: &str) -> Label<'a, Message> {
        let style = fonts::heading(look);
        let text = text(words.to_string())
            .font(style.font)
            .size(style.size)
            .color(paint::color(look.colors.ink));
        Label {
            words: words.to_string(),
            text: text.into(),
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Label<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Id>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Id::unique())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.text)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.text));
    }

    fn size(&self) -> Size<Length> {
        self.text.as_widget().size()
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
        self.text.as_widget_mut().layout(child, renderer, limits)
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
            self.text
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let area = layout.bounds();
        let mut node = Node::new(Role::Label);
        // For a label, the words are its value.
        node.set_value(self.words.clone());
        node.set_bounds(Rect::new(
            f64::from(area.x),
            f64::from(area.y),
            f64::from(area.x + area.width),
            f64::from(area.y + area.height),
        ));
        let id = tree.state.downcast_ref::<Id>().clone();
        A11yTree::node_with_child_tree(A11yNode::new(node, id), A11yTree::default())
    }
}

impl<'a, Message: 'a> From<Label<'a, Message>> for Element<'a, Message> {
    fn from(label: Label<'a, Message>) -> Self {
        Element::new(label)
    }
}
