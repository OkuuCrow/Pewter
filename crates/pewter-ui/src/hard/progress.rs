// The progress bar and the level meter: a sunken trough with a filled part. The
// progress bar's fill is one of the few places a gradient (a smooth color
// change) is allowed. A level meter is flat and split into blocks. Screen
// readers are told how far along either one is.

use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Renderer as _, Widget, layout, renderer};
use iced::{Gradient, Length, Radians, Rectangle, Renderer, Size, Theme, gradient, mouse};
use iced_accessibility::accesskit::{Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::paint;
use crate::direction;

const WIDTH: f32 = 180.0;
const HEIGHT: f32 = 12.0;

pub struct ProgressBar {
    look: Look,
    name: String,
    done: f32,
    meter: bool,
}

impl ProgressBar {
    pub fn new(look: &Look, name: &str, done: f32) -> ProgressBar {
        ProgressBar {
            look: look.clone(),
            name: name.to_string(),
            done: done.clamp(0.0, 1.0),
            meter: false,
        }
    }

    /// Makes it a level meter, such as for how loud a microphone hears you.
    pub fn meter(mut self) -> Self {
        self.meter = true;
        self
    }
}

/// A level meter's fill: separate blocks, lit up to the level.
fn blocks(renderer: &mut Renderer, look: &Look, level: f32, area: Rectangle) {
    const COUNT: u8 = 20;
    let inside = paint::shrink(area, 2.0);
    let step = inside.width / f32::from(COUNT);
    let lit = (level * f32::from(COUNT)).round() as u8;
    // Always the same number of pieces; the unlit ones are see-through. See
    // "Keep the number of pieces steady" in docs/learn/widgets.md.
    for index in 0..COUNT {
        let block = Rectangle {
            x: (inside.x + f32::from(index) * step).round(),
            width: (step - 2.0).max(1.0),
            ..inside
        };
        let block = direction::flip(block, inside);
        let color = if index < lit {
            paint::color(look.colors.accent)
        } else {
            iced::Color::TRANSPARENT
        };
        paint::fill(renderer, block, color);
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

        if self.meter {
            blocks(renderer, &self.look, self.done, area);
            return;
        }
        let mut filled = paint::shrink(area, 1.0);
        filled.width *= self.done;
        let filled = direction::flip(filled, paint::shrink(area, 1.0));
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
        let mut node = Node::new(if self.meter {
            Role::Meter
        } else {
            Role::ProgressIndicator
        });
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
