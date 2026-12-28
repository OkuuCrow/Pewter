// The progress bar widget: a sunken trough with a filled part. The fill is one
// of the few places section 6.2 allows a gradient (a smooth color change).
// Screen readers are told how far along it is.

use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Renderer as _, Widget, layout, renderer};
use iced::{Gradient, Length, Radians, Rectangle, Renderer, Size, Theme, gradient, mouse};
use iced_accessibility::accesskit::{Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::paint;

const WIDTH: f32 = 180.0;
const HEIGHT: f32 = 12.0;

pub struct ProgressBar {
    look: Look,
    name: String,
    done: f32,
}

impl ProgressBar {
    pub fn new(look: &Look, name: &str, done: f32) -> ProgressBar {
        ProgressBar {
            look: look.clone(),
            name: name.to_string(),
            done: done.clamp(0.0, 1.0),
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for ProgressBar {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fixed(HEIGHT))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(WIDTH, HEIGHT))
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let colors = self.look.colors;
        let area = layout.bounds();
        let edge = paint::color(colors.edge);
        paint::rounded(renderer, area, 0.0, paint::color(colors.paper), Some(edge));

        let mut filled = paint::shrink(area, 1.0);
        filled.width *= self.done;
        // Half a turn makes the gradient run from the top down.
        let shading = gradient::Linear::new(Radians(std::f32::consts::PI))
            .add_stop(0.0, paint::color(colors.accent_light))
            .add_stop(0.5, paint::color(colors.accent))
            .add_stop(1.0, paint::color(colors.accent_dark));
        let quad = renderer::Quad {
            bounds: filled,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, Gradient::Linear(shading));
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let area = layout.bounds();
        let mut node = Node::new(Role::ProgressIndicator);
        node.set_label(self.name.clone());
        node.set_bounds(Rect::new(
            f64::from(area.x),
            f64::from(area.y),
            f64::from(area.x + area.width),
            f64::from(area.y + area.height),
        ));
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(100.0);
        node.set_numeric_value(f64::from(self.done * 100.0));
        let id = tree.state.downcast_ref::<iced::advanced::widget::Id>();
        A11yTree::node_with_child_tree(A11yNode::new(node, id.clone()), A11yTree::default())
    }

    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        iced::advanced::widget::tree::Tag::of::<iced::advanced::widget::Id>()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        // Made once and kept, so a screen reader can follow the same bar.
        iced::advanced::widget::tree::State::new(iced::advanced::widget::Id::unique())
    }
}
