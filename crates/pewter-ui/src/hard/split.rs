// Two panes side by side with a bar between them that can be dragged to give
// one more room. The bar also takes the keyboard: Left and Right move it.
//
// The app owns how wide the left pane is. Like group_box.rs this is a wrapper,
// around two things. Input handling is in split_input.rs.

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_accessibility::accesskit::{Action, Node, Orientation, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::memory::Memory;
use super::paint;
use crate::direction;

#[path = "split_input.rs"]
mod input;

/// How thick the bar between the panes is.
const BAR: f32 = 7.0;
/// Neither pane can be made narrower than this.
const SMALLEST: f32 = 40.0;

pub struct Split<'a, Message> {
    look: Look,
    name: String,
    size: Size,
    /// How wide the left pane is.
    left: f32,
    on_move: fn(f32) -> Message,
    panes: [Element<'a, Message>; 2],
}

impl<'a, Message> Split<'a, Message> {
    pub fn new(
        look: &Look,
        name: &str,
        size: Size,
        left: f32,
        on_move: fn(f32) -> Message,
        panes: [Element<'a, Message>; 2],
    ) -> Self {
        let furthest = (size.width - BAR - SMALLEST).max(SMALLEST);
        Split {
            look: look.clone(),
            name: name.to_string(),
            size,
            left: left.clamp(SMALLEST, furthest).round(),
            on_move,
            panes,
        }
    }

    fn bar(&self, area: Rectangle) -> Rectangle {
        let bar = Rectangle {
            x: area.x + self.left,
            width: BAR,
            ..area
        };
        direction::flip(bar, area)
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Split<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Memory>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Memory::new())
    }

    fn children(&self) -> Vec<Tree> {
        self.panes.iter().map(Tree::new).collect()
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut self.panes);
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
        )
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, _: &layout::Limits) -> layout::Node {
        let right = self.size.width - self.left - BAR;
        let spots = [(0.0, self.left), (self.left + BAR, right)];
        let nodes = self
            .panes
            .iter_mut()
            .zip(&mut tree.children)
            .zip(spots)
            .map(|((pane, tree), (x, width))| {
                let room = layout::Limits::new(Size::ZERO, Size::new(width, self.size.height));
                let node = pane.as_widget_mut().layout(tree, renderer, &room);
                let x = direction::start(x, width, self.size.width);
                node.move_to(Point::new(x, 0.0))
            })
            .collect();
        layout::Node::with_children(self.size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let memory = tree.state.downcast_mut::<Memory>();
        let id = memory.id.clone();
        operation.focusable(Some(&id), self.bar(layout.bounds()), memory);
        for ((pane, tree), layout) in self
            .panes
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            pane.as_widget_mut()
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
        for ((pane, tree), layout) in self
            .panes
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            pane.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        if !shell.is_event_captured() {
            let memory = tree.state.downcast_mut::<Memory>();
            self.handle(memory, event, cursor, layout.bounds(), shell);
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
        if cursor.is_over(self.bar(layout.bounds())) {
            mouse::Interaction::ResizingHorizontally
        } else {
            mouse::Interaction::default()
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
        overlay::from_children(
            &mut self.panes,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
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
        for ((pane, tree), layout) in self.panes.iter().zip(&tree.children).zip(layout.children()) {
            // Whatever does not fit in a pane is cut off at the bar.
            renderer.with_layer(layout.bounds(), |renderer| {
                let pane = pane.as_widget();
                pane.draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
        }
        let colors = self.look.colors;
        let memory = tree.state.downcast_ref::<Memory>();
        let focused = memory.focused;
        let edge = paint::color(if focused { colors.accent } else { colors.edge });
        let bar = self.bar(layout.bounds());
        let face = paint::raised_face(&self.look, cursor.is_over(bar), memory.held);
        paint::rounded(renderer, bar, 0.0, face, Some(edge));
        let (hi, lo) = (paint::color(colors.hi), paint::color(colors.lo));
        paint::bevel(renderer, paint::shrink(bar, 1.0), 0.0, hi, lo);
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, cursor: mouse::Cursor) -> A11yTree {
        let bar = self.bar(layout.bounds());
        let mut node = Node::new(Role::Splitter);
        node.set_label(self.name.clone());
        node.set_bounds(Rect::new(
            f64::from(bar.x),
            f64::from(bar.y),
            f64::from(bar.x + bar.width),
            f64::from(bar.y + bar.height),
        ));
        node.set_orientation(Orientation::Vertical);
        node.set_numeric_value(f64::from(self.left));
        node.set_min_numeric_value(f64::from(SMALLEST));
        node.set_max_numeric_value(f64::from(self.size.width - BAR - SMALLEST));
        node.add_action(Action::Focus);
        node.add_action(Action::SetValue);
        let id = tree.state.downcast_ref::<Memory>().id.clone();
        let bar = A11yTree::node_with_child_tree(A11yNode::new(node, id), A11yTree::default());
        let panes = self
            .panes
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((pane, tree), layout)| pane.as_widget().a11y_nodes(layout, tree, cursor));
        A11yTree::join(std::iter::once(bar).chain(panes))
    }
}

impl<'a, Message: 'a> From<Split<'a, Message>> for Element<'a, Message> {
    fn from(split: Split<'a, Message>) -> Self {
        Element::new(split)
    }
}
