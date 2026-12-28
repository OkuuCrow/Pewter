// A group box: a thin frame with a title set into its top line, around some
// other controls.
//
// It is a wrapper, which means almost everything has to be handed on to what is
// inside it: layout, events, focus, drawing, pop-ups, and the screen reader
// tree. If one of those is forgotten, the controls inside look right but stop
// working in that one way.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::widget::text;
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_accessibility::accesskit::{Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::paint;
use crate::direction;
use crate::fonts;

/// Space between the frame and what is inside it.
const PADDING: f32 = 10.0;
/// How far in from the left the title starts.
const TITLE_LEFT: f32 = 12.0;
/// Gap in the frame on each side of the title.
const TITLE_GAP: f32 = 5.0;

/// Where the contents (not the title) ended up.
fn content_layout(layout: Layout<'_>) -> Option<Layout<'_>> {
    layout.children().nth(1)
}

pub struct GroupBox<'a, Message> {
    look: Look,
    name: String,
    /// The title, then the contents.
    parts: [Element<'a, Message>; 2],
}

impl<'a, Message: 'a> GroupBox<'a, Message> {
    pub fn new(look: &Look, name: &str, content: Element<'a, Message>) -> Self {
        let style = fonts::heading(look);
        let title = text(name.to_string())
            .font(style.font)
            .size(style.size)
            .color(paint::color(look.colors.ink));
        GroupBox {
            look: look.clone(),
            name: name.to_string(),
            parts: [title.into(), content],
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for GroupBox<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Id>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Id::unique())
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut self.parts);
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
        let [title, content] = &mut self.parts;
        let [title_tree, content_tree] = tree.children.as_mut_slice() else {
            return layout::Node::new(Size::ZERO);
        };
        let inner = limits.shrink(Size::new(PADDING * 2.0, PADDING * 3.0));
        let title = title
            .as_widget_mut()
            .layout(title_tree, renderer, &inner.loose());
        let content = content
            .as_widget_mut()
            .layout(content_tree, renderer, &inner.loose());

        let title_size = title.size();
        let content_size = content.size();
        let width = content_size.width.max(title_size.width + TITLE_LEFT) + PADDING * 2.0;
        let content_top = title_size.height + PADDING / 2.0;
        let size = Size::new(width, content_top + content_size.height + PADDING);
        let left = direction::start(TITLE_LEFT, title_size.width, width);
        let title = title.move_to(Point::new(left, 0.0));
        let left = direction::start(PADDING, content_size.width, width);
        let content = content.move_to(Point::new(left, content_top));
        layout::Node::with_children(size, vec![title, content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (Some(state), Some(layout)) = (tree.children.get_mut(1), content_layout(layout)) else {
            return;
        };
        let [_, content] = &mut self.parts;
        content
            .as_widget_mut()
            .operate(state, layout, renderer, operation);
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
        let (Some(state), Some(layout)) = (tree.children.get_mut(1), content_layout(layout)) else {
            return;
        };
        let [_, content] = &mut self.parts;
        content.as_widget_mut().update(
            state, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        let (Some(state), Some(layout)) = (tree.children.get(1), content_layout(layout)) else {
            return mouse::Interaction::default();
        };
        let [_, content] = &self.parts;
        content
            .as_widget()
            .mouse_interaction(state, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.children.get_mut(1)?;
        let layout = content_layout(layout)?;
        let [_, content] = &mut self.parts;
        content
            .as_widget_mut()
            .overlay(state, layout, renderer, viewport, translation)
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
        let Some(title) = layout.children().next() else {
            return;
        };
        let area = layout.bounds();
        let top = (title.bounds().height / 2.0).round();
        let frame = Rectangle {
            y: area.y + top,
            height: area.height - top,
            ..area
        };
        let colors = self.look.colors;
        let face = paint::color(colors.face);
        paint::rounded(
            renderer,
            frame,
            3.0,
            face,
            Some(paint::color(self.look.frame_ink())),
        );
        // Cover the frame's line where the title goes.
        let gap = Rectangle {
            x: title.bounds().x - TITLE_GAP,
            width: title.bounds().width + TITLE_GAP * 2.0,
            ..title.bounds()
        };
        paint::fill(renderer, gap, face);

        for (part, (state, layout)) in self
            .parts
            .iter()
            .zip(tree.children.iter().zip(layout.children()))
        {
            part.as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, cursor: mouse::Cursor) -> A11yTree {
        let area = layout.bounds();
        let mut node = Node::new(Role::Group);
        node.set_label(self.name.clone());
        node.set_bounds(Rect::new(
            f64::from(area.x),
            f64::from(area.y),
            f64::from(area.x + area.width),
            f64::from(area.y + area.height),
        ));
        let inside = match (tree.children.get(1), content_layout(layout)) {
            (Some(state), Some(layout)) => {
                let [_, content] = &self.parts;
                content.as_widget().a11y_nodes(layout, state, cursor)
            }
            _ => A11yTree::default(),
        };
        let id = tree.state.downcast_ref::<Id>().clone();
        A11yTree::node_with_child_tree(A11yNode::new(node, id), inside)
    }
}

impl<'a, Message: 'a> From<GroupBox<'a, Message>> for Element<'a, Message> {
    fn from(group: GroupBox<'a, Message>) -> Self {
        Element::new(group)
    }
}
