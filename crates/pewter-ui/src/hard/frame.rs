// The framed places that hold other controls: a toolbar across the top, a
// status line across the bottom, an alert box, and a sheet (an alert that hangs
// from the top of its window).
//
// Like group_box.rs, this is a wrapper and must hand everything on to what is
// inside it. Drawing and the screen reader part are in frame_draw.rs.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

#[path = "frame_draw.rs"]
mod draw;

/// How wide an alert or a sheet is.
const BOX_WIDTH: f32 = 250.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Toolbar,
    StatusLine,
    Alert,
    Sheet,
}

impl Kind {
    /// Space between the frame's edge and what is inside.
    fn padding(self) -> f32 {
        match self {
            Kind::Toolbar => 6.0,
            Kind::StatusLine => 4.0,
            Kind::Alert | Kind::Sheet => 14.0,
        }
    }

    /// Strips stretch across; boxes have their own width.
    fn is_strip(self) -> bool {
        matches!(self, Kind::Toolbar | Kind::StatusLine)
    }
}

pub struct Frame<'a, Message> {
    look: Look,
    kind: Kind,
    name: String,
    content: Element<'a, Message>,
}

impl<'a, Message> Frame<'a, Message> {
    pub fn new(look: &Look, kind: Kind, name: &str, content: Element<'a, Message>) -> Self {
        Frame {
            look: look.clone(),
            kind,
            name: name.to_string(),
            content,
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Frame<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Id>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Id::unique())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        let width = if self.kind.is_strip() {
            Length::Fill
        } else {
            Length::Fixed(BOX_WIDTH)
        };
        Size::new(width, Length::Shrink)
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
        let padding = self.kind.padding();
        let width = if self.kind.is_strip() {
            limits.max().width
        } else {
            BOX_WIDTH.min(limits.max().width)
        };
        let inner = limits
            .max_width(width)
            .shrink(Size::new(padding * 2.0, padding * 2.0));
        let content = self
            .content
            .as_widget_mut()
            .layout(child, renderer, &inner.loose());
        let size = Size::new(width, content.size().height + padding * 2.0);
        let content = content.move_to(Point::new(padding, padding));
        layout::Node::with_children(size, vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(tree), Some(layout)) = (tree.children.first_mut(), layout.children().next()) {
            self.content
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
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
        if let (Some(tree), Some(layout)) = (tree.children.first_mut(), layout.children().next()) {
            self.content.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match (tree.children.first(), layout.children().next()) {
            (Some(tree), Some(layout)) => self
                .content
                .as_widget()
                .mouse_interaction(tree, layout, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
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
        let tree = tree.children.first_mut()?;
        let layout = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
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
        draw::frame(renderer, &self.look, self.kind, layout.bounds());
        if let (Some(tree), Some(layout)) = (tree.children.first(), layout.children().next()) {
            let content = self.content.as_widget();
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, cursor: mouse::Cursor) -> A11yTree {
        let node = draw::describe(self.kind, &self.name, layout.bounds());
        let inside = match (tree.children.first(), layout.children().next()) {
            (Some(tree), Some(layout)) => self.content.as_widget().a11y_nodes(layout, tree, cursor),
            _ => A11yTree::default(),
        };
        let id = tree.state.downcast_ref::<Id>().clone();
        A11yTree::node_with_child_tree(A11yNode::new(node, id), inside)
    }
}

impl<'a, Message: 'a> From<Frame<'a, Message>> for Element<'a, Message> {
    fn from(frame: Frame<'a, Message>) -> Self {
        Element::new(frame)
    }
}
