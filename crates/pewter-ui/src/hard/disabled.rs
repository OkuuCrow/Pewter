// Switches off whatever it wraps: the control ignores the mouse and keyboard,
// the Tab key skips it, it looks faded, and screen readers are told it is
// unavailable. One wrapper does this for every control.
//
// Buttons, checkboxes, sliders and text fields have their own disabled look
// when given nothing to do; this is for everything else.

use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::{Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::A11yTree;
use pewter_theme::Look;

use super::paint;

/// How much of the gray behind is laid over the control.
const FADE: f32 = 0.55;

pub struct Disabled<'a, Message> {
    wash: Color,
    content: Element<'a, Message>,
}

impl<'a, Message> Disabled<'a, Message> {
    pub fn new(look: &Look, content: Element<'a, Message>) -> Self {
        let face = paint::color(look.colors.face);
        Disabled {
            wash: Color { a: FADE, ..face },
            content,
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Disabled<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    // The wrapper keeps no state of its own, so the control keeps its state
    // when it is switched off and on again.
    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&mut self, tree: &mut Tree) {
        self.content.as_widget_mut().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // Only redraws get through, so animations inside still run.
        if matches!(event, Event::Window(_)) {
            let nowhere = mouse::Cursor::Unavailable;
            self.content.as_widget_mut().update(
                tree, event, layout, nowhere, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let nowhere = mouse::Cursor::Unavailable;
        let content = self.content.as_widget();
        content.draw(tree, renderer, theme, style, layout, nowhere, viewport);
        // A new layer, so the fade goes over the words too.
        renderer.with_layer(layout.bounds(), |renderer| {
            paint::fill(renderer, layout.bounds(), self.wash);
        });
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, cursor: mouse::Cursor) -> A11yTree {
        let mut nodes = self.content.as_widget().a11y_nodes(layout, tree, cursor);
        for node in nodes.root_mut() {
            node.node_mut().set_disabled();
            node.node_mut().clear_actions();
        }
        for node in nodes.children_mut() {
            node.node_mut().set_disabled();
            node.node_mut().clear_actions();
        }
        nodes
    }
}

impl<'a, Message: 'a> From<Disabled<'a, Message>> for Element<'a, Message> {
    fn from(disabled: Disabled<'a, Message>) -> Self {
        Element::new(disabled)
    }
}
