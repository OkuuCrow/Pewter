// A row of tabs joined to the framed page under them.
//
// The frame's top line runs under the tabs. It is drawn first and the tabs
// second, one pixel lower than they would sit, so the chosen tab (which has no
// bottom line) opens into the page.
//
// Like group_box.rs, this is a wrapper: it has two parts, the row of tabs and
// the page, and must hand everything on to both.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::keyboard;
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use iced_accessibility::accesskit::{Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::paint;
use super::tab_keys::{self, Find, Give};
use crate::direction;

/// Space between the frame and what is on the page.
const PADDING: f32 = 12.0;
/// How far the first tab sits from the page's left corner.
const TAB_INDENT: f32 = 8.0;

pub struct TabPage<'a, Message> {
    look: Look,
    name: String,
    on_pick: fn(usize) -> Message,
    /// The row of tabs, then the page.
    parts: [Element<'a, Message>; 2],
}

impl<'a, Message> TabPage<'a, Message> {
    pub fn new(
        look: &Look,
        name: &str,
        on_pick: fn(usize) -> Message,
        tabs: Element<'a, Message>,
        page: Element<'a, Message>,
    ) -> Self {
        TabPage {
            look: look.clone(),
            name: name.to_string(),
            on_pick,
            parts: [tabs, page],
        }
    }
}

impl<Message> TabPage<'_, Message> {
    /// If an arrow key was pressed on a tab, moves to the next one over.
    fn arrow(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
            return;
        };
        let [tabs, _] = &mut self.parts;
        let (Some(state), Some(spot)) = (tree.children.first_mut(), layout.children().next())
        else {
            return;
        };
        let mut found = Find::default();
        tabs.as_widget_mut()
            .operate(state, spot, renderer, &mut found);
        if let Some(to) = tab_keys::next(&found, key) {
            let mut give = Give { to, count: 0 };
            tabs.as_widget_mut()
                .operate(state, spot, renderer, &mut give);
            shell.publish((self.on_pick)(to));
            shell.capture_event();
            shell.request_redraw();
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for TabPage<'_, Message> {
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
        let [tabs, page] = &mut self.parts;
        let [tabs_tree, page_tree] = tree.children.as_mut_slice() else {
            return layout::Node::new(Size::ZERO);
        };
        let inner = limits.shrink(Size::new(PADDING * 2.0, PADDING * 2.0));
        let tabs = tabs
            .as_widget_mut()
            .layout(tabs_tree, renderer, &inner.loose());
        let page = page
            .as_widget_mut()
            .layout(page_tree, renderer, &inner.loose());

        let tabs_size = tabs.size();
        let page_size = page.size();
        let width = (page_size.width + PADDING * 2.0).max(tabs_size.width + TAB_INDENT * 2.0);
        // The tabs overlap the frame's top line by one pixel.
        let frame_top = tabs_size.height - 1.0;
        let size = Size::new(width, frame_top + page_size.height + PADDING * 2.0);
        let left = direction::start(TAB_INDENT, tabs_size.width, width);
        let tabs = tabs.move_to(Point::new(left, 0.0));
        let left = direction::start(PADDING, page_size.width, width);
        let page = page.move_to(Point::new(left, frame_top + PADDING));
        layout::Node::with_children(size, vec![tabs, page])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for (part, (state, layout)) in self
            .parts
            .iter_mut()
            .zip(tree.children.iter_mut().zip(layout.children()))
        {
            part.as_widget_mut()
                .operate(state, layout, renderer, operation);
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
        self.arrow(tree, event, layout, renderer, shell);
        for (part, (state, layout)) in self
            .parts
            .iter_mut()
            .zip(tree.children.iter_mut().zip(layout.children()))
        {
            part.as_widget_mut().update(
                state, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        let mut wanted = mouse::Interaction::default();
        for (part, (state, layout)) in self
            .parts
            .iter()
            .zip(tree.children.iter().zip(layout.children()))
        {
            wanted = wanted.max(
                part.as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer),
            );
        }
        wanted
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        // Only the page can open pop-ups; tabs never do.
        let [_, page] = &mut self.parts;
        let state = tree.children.get_mut(1)?;
        let layout = layout.children().nth(1)?;
        page.as_widget_mut()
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
        let area = layout.bounds();
        let Some(tabs) = layout.children().next() else {
            return;
        };
        let top = tabs.bounds().height - 1.0;
        let frame = Rectangle {
            y: area.y + top,
            height: area.height - top,
            ..area
        };
        let colors = self.look.colors;
        let edge = paint::color(colors.edge);
        paint::rounded(renderer, frame, 0.0, paint::color(colors.face), Some(edge));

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
        let mut node = Node::new(Role::TabList);
        node.set_label(self.name.clone());
        node.set_bounds(Rect::new(
            f64::from(area.x),
            f64::from(area.y),
            f64::from(area.x + area.width),
            f64::from(area.y + area.height),
        ));
        let inside = self
            .parts
            .iter()
            .zip(tree.children.iter().zip(layout.children()))
            .map(|(part, (state, layout))| part.as_widget().a11y_nodes(layout, state, cursor));
        let id = tree.state.downcast_ref::<Id>().clone();
        A11yTree::node_with_child_tree(A11yNode::new(node, id), A11yTree::join(inside))
    }
}

impl<'a, Message: 'a> From<TabPage<'a, Message>> for Element<'a, Message> {
    fn from(tabs: TabPage<'a, Message>) -> Self {
        Element::new(tabs)
    }
}
