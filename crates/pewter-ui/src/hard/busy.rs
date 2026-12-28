// The two controls that move while work of unknown length goes on: a striped
// progress bar and a spinner.
//
// Nothing in the toolkit moves by itself. Each time the widget is drawn it asks
// to be drawn again a little later, and works out how far the animation has got
// from the time since it first appeared. When it is no longer on screen, nobody
// asks, so it costs nothing.

use std::time::{Duration, Instant};

use iced::advanced::widget::{Id, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse, window};
use iced_accessibility::accesskit::{Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

#[path = "busy_draw.rs"]
mod draw;

/// Time between two pictures of the animation.
const FRAME: Duration = Duration::from_millis(80);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Stripes,
    Spinner,
}

struct State {
    id: Id,
    started: Instant,
}

pub struct Busy {
    look: Look,
    shape: Shape,
    name: String,
    still: bool,
}

impl Busy {
    pub fn new(look: &Look, shape: Shape, name: &str) -> Busy {
        Busy {
            look: look.clone(),
            shape,
            name: name.to_string(),
            still: false,
        }
    }

    /// Stops the movement: for picture tests, and for people who turn
    /// animation off.
    pub fn still(mut self, still: bool) -> Self {
        self.still = still;
        self
    }

    fn pixel_size(&self) -> Size {
        match self.shape {
            Shape::Stripes => Size::new(180.0, 12.0),
            Shape::Spinner => Size::new(16.0, 16.0),
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Busy {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            id: Id::unique(),
            started: Instant::now(),
        })
    }

    fn size(&self) -> Size<Length> {
        let size = self.pixel_size();
        Size::new(Length::Fixed(size.width), Length::Fixed(size.height))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(self.pixel_size())
    }

    fn update(
        &mut self,
        _: &mut Tree,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && !self.still
        {
            shell.request_redraw_at(*now + FRAME);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let step = if self.still {
            0
        } else {
            let started = tree.state.downcast_ref::<State>().started;
            (started.elapsed().as_millis() / FRAME.as_millis()) as u32
        };
        match self.shape {
            Shape::Stripes => draw::stripes(renderer, &self.look, step, layout.bounds()),
            Shape::Spinner => draw::spinner(renderer, &self.look, step, layout.bounds()),
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let area = layout.bounds();
        // A progress bar with no number means "working, no telling how long".
        let mut node = Node::new(Role::ProgressIndicator);
        node.set_label(self.name.clone());
        node.set_bounds(Rect::new(
            f64::from(area.x),
            f64::from(area.y),
            f64::from(area.x + area.width),
            f64::from(area.y + area.height),
        ));
        let id = tree.state.downcast_ref::<State>().id.clone();
        A11yTree::node_with_child_tree(A11yNode::new(node, id), A11yTree::default())
    }
}

impl<'a, Message: 'a> From<Busy> for Element<'a, Message> {
    fn from(busy: Busy) -> Self {
        Element::new(busy)
    }
}
