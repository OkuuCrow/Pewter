// A window onto something too tall to fit, with a scroll bar beside it. The bar
// has an arrow at each end. Pressing the track moves a page, dragging the thumb
// moves the content with it, and the wheel and keyboard work too.
//
// Unlike a slider, the app does not own the position: how far you have scrolled
// is nobody's business but the view's.
//
// The trick: scrolling really moves the content's layout up, so every control
// inside is where it looks like it is, for the mouse and for screen readers.
// We then draw it clipped to the view, and hide the mouse from it when the
// mouse is outside. Input handling is in scroll_input.rs.

use std::time::Instant;

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::{
    Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, window,
};
use iced_accessibility::A11yTree;
use pewter_theme::{Look, metrics};

use super::memory::Memory;
use super::scroll_bar::{Bar, Part};
use super::scroll_math::Sizes;
use crate::direction;

#[path = "scroll_follow.rs"]
mod follow;
#[path = "scroll_input.rs"]
mod input;

/// What the view remembers between redraws.
pub struct State {
    pub memory: Memory,
    /// How far down we have scrolled.
    pub offset: f32,
    /// The part of the bar being held down.
    pub held: Option<Part>,
    /// While dragging: how far below the thumb's top the mouse took hold.
    pub grip: f32,
    /// While an arrow or the track is held: when to move again.
    pub repeat_at: Option<Instant>,
    /// The focused control the view last followed, by its place.
    pub followed: Option<(f32, f32)>,
}

pub struct ScrollView<'a, Message> {
    look: Look,
    name: String,
    height: f32,
    content: Element<'a, Message>,
}

impl<'a, Message> ScrollView<'a, Message> {
    pub fn new(look: &Look, name: &str, height: f32, content: Element<'a, Message>) -> Self {
        ScrollView {
            look: look.clone(),
            name: name.to_string(),
            height,
            content,
        }
    }
}

/// The part of the view that shows content: everything left of the bar.
fn window_of(area: Rectangle) -> Rectangle {
    let left = Rectangle {
        width: (area.width - metrics::SCROLL_BAR).max(0.0),
        ..area
    };
    direction::flip(left, area)
}

/// The mouse, but only while it is over the part that shows content.
fn inside(cursor: mouse::Cursor, window: Rectangle) -> mouse::Cursor {
    if cursor.is_over(window) {
        cursor
    } else {
        mouse::Cursor::Unavailable
    }
}

fn sizes(layout: Layout<'_>) -> Sizes {
    let content = layout.children().next();
    let view = layout.bounds().height;
    Sizes {
        content: content.map_or(0.0, |child| child.bounds().height),
        view,
        track: Bar::beside(layout.bounds()).track().height,
    }
}

impl<Message> Widget<Message, Theme, Renderer> for ScrollView<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            memory: Memory::new(),
            offset: 0.0,
            held: None,
            grip: 0.0,
            repeat_at: None,
            followed: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(self.height))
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
        let width = (limits.max().width - metrics::SCROLL_BAR).max(0.0);
        let endless = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let content = self
            .content
            .as_widget_mut()
            .layout(child, renderer, &endless);
        let size = content.size();
        let state = tree.state.downcast_mut::<State>();
        let furthest = (size.height - self.height).max(0.0);
        state.offset = state.offset.clamp(0.0, furthest);
        let outer = Size::new(size.width + metrics::SCROLL_BAR, self.height);
        let left = direction::start(0.0, size.width, outer.width);
        let content = content.move_to(Point::new(left, -state.offset));
        layout::Node::with_children(outer, vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        if sizes(layout).furthest() > 0.0 {
            let id = state.memory.id.clone();
            operation.focusable(Some(&id), layout.bounds(), &mut state.memory);
        }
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
        let window = window_of(layout.bounds());
        let (Some(child), Some(spot)) = (tree.children.first_mut(), layout.children().next())
        else {
            return;
        };
        // The content hears about everything first.
        self.content.as_widget_mut().update(
            child,
            event,
            spot,
            inside(cursor, window),
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            let state = tree.state.downcast_mut::<State>();
            let children = tree.children.as_mut_slice();
            follow::follow(state, &mut self.content, children, layout, renderer, shell);
        }
        if !shell.is_event_captured() {
            let state = tree.state.downcast_mut::<State>();
            input::handle(state, event, cursor, layout, shell);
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
        let window = window_of(layout.bounds());
        match (tree.children.first(), layout.children().next()) {
            (Some(tree), Some(spot)) => self.content.as_widget().mouse_interaction(
                tree,
                spot,
                inside(cursor, window),
                viewport,
                renderer,
            ),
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
        _: &Rectangle,
    ) {
        let window = window_of(layout.bounds());
        if let (Some(child), Some(spot)) = (tree.children.first(), layout.children().next()) {
            renderer.with_layer(window, |renderer| {
                let content = self.content.as_widget();
                let cursor = inside(cursor, window);
                content.draw(child, renderer, theme, style, spot, cursor, &window);
            });
        }
        let state = tree.state.downcast_ref::<State>();
        let thumb = sizes(layout).thumb(state.offset);
        let bar = Bar::beside(layout.bounds());
        let focused = state.memory.focused;
        let pointer = cursor.position();
        bar.draw(renderer, &self.look, thumb, focused, pointer, state.held);
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, cursor: mouse::Cursor) -> A11yTree {
        let state = tree.state.downcast_ref::<State>();
        let bar = input::describe(&self.name, state, layout);
        match (tree.children.first(), layout.children().next()) {
            (Some(child), Some(spot)) => {
                let content = self.content.as_widget().a11y_nodes(spot, child, cursor);
                A11yTree::join([bar, content].into_iter())
            }
            _ => bar,
        }
    }
}

impl<'a, Message: 'a> From<ScrollView<'a, Message>> for Element<'a, Message> {
    fn from(view: ScrollView<'a, Message>) -> Self {
        Element::new(view)
    }
}
