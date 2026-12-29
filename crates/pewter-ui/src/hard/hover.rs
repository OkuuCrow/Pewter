// A wrapper that adds something to a control without changing it: a tooltip
// that appears when the mouse rests on it, or a menu that opens with the right
// mouse button. The control inside works exactly as before.
//
// Like group_box.rs, everything must be handed on to what is inside. What the
// mouse and keys do here is in hover_input.rs.

use std::time::Instant;

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::{
    Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, window,
};
use iced_accessibility::A11yTree;
use pewter_theme::Look;

use super::focus_find::Find;
use super::memory::Memory;
use super::menu_list::{MenuList, MenuState};
use super::tooltip::Bubble;

#[path = "hover_input.rs"]
mod input;

/// What the wrapper adds.
pub enum Extra<Message> {
    /// Draws a row's parts from right to left.
    Mirrored,
    Tooltip(String),
    ContextMenu {
        items: Vec<String>,
        on_pick: fn(usize) -> Message,
    },
}

pub struct State {
    memory: Memory,
    menu: MenuState,
    menu_id: Id,
    rows: Vec<Id>,
    /// When the tooltip should appear, while the mouse is resting.
    show_at: Option<Instant>,
    /// Where the tooltip is showing.
    bubble_at: Option<Point>,
    /// The control inside had the keyboard at the last redraw.
    had_keyboard: bool,
}

pub struct Hover<'a, Message> {
    /// Needed to draw a menu or a note.
    look: Option<Look>,
    extra: Extra<Message>,
    content: Element<'a, Message>,
}

/// `row` with its parts drawn from right to left.
pub fn mirrored_row<'a, Message: 'a>(row: Element<'a, Message>) -> Element<'a, Message> {
    Element::new(Hover {
        look: None,
        extra: Extra::Mirrored,
        content: row,
    })
}

impl<'a, Message> Hover<'a, Message> {
    pub fn new(look: &Look, extra: Extra<Message>, content: Element<'a, Message>) -> Self {
        Hover {
            look: Some(look.clone()),
            extra,
            content,
        }
    }

    fn row_count(&self) -> usize {
        match &self.extra {
            Extra::ContextMenu { items, .. } => items.len(),
            Extra::Tooltip(_) | Extra::Mirrored => 0,
        }
    }
}

/// The same parts, each moved to the other side.
fn mirrored(row: layout::Node) -> layout::Node {
    let whole = row.size();
    let parts = row.children().iter().map(|part| {
        let area = part.bounds();
        let x = whole.width - area.x - area.width;
        part.clone().move_to(Point::new(x, area.y))
    });
    layout::Node::with_children(whole, parts.collect())
}

impl<Message> Widget<Message, Theme, Renderer> for Hover<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            memory: Memory::new(),
            menu: MenuState::default(),
            menu_id: Id::unique(),
            rows: (0..self.row_count()).map(|_| Id::unique()).collect(),
            show_at: None,
            bubble_at: None,
            had_keyboard: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.rows.resize_with(self.row_count(), Id::unique);
        tree.diff_children(std::slice::from_mut(&mut self.content));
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
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let content = self.content.as_widget_mut().layout(child, renderer, limits);
        let content = if matches!(self.extra, Extra::Mirrored) {
            mirrored(content)
        } else {
            content
        };
        layout::Node::with_children(content.size(), vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // Only a context menu takes the keyboard.
        if matches!(self.extra, Extra::ContextMenu { .. }) {
            let memory = &mut tree.state.downcast_mut::<State>().memory;
            let id = memory.id.clone();
            operation.focusable(Some(&id), layout.bounds(), memory);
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
        let (Some(child), Some(spot)) = (tree.children.first_mut(), layout.children().next())
        else {
            return;
        };
        self.content.as_widget_mut().update(
            child, event, spot, cursor, renderer, clipboard, shell, viewport,
        );
        let keyboard = if matches!(self.extra, Extra::Tooltip(_))
            && matches!(event, Event::Window(window::Event::RedrawRequested(_)))
        {
            let mut found = Find::default();
            let widget = self.content.as_widget_mut();
            widget.operate(child, spot, renderer, &mut found);
            Some(found.at.is_some())
        } else {
            None
        };
        let state = tree.state.downcast_mut::<State>();
        if let Some(focused) = keyboard {
            input::keyboard_tooltip(state, focused, layout.bounds(), shell);
        }
        input::handle(state, &self.extra, event, cursor, layout.bounds(), shell);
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
        let state = tree.state.downcast_mut::<State>();
        match &self.extra {
            Extra::ContextMenu { items, on_pick } if state.menu.anchor.is_some() => {
                Some(overlay::Element::new(Box::new(MenuList {
                    look: self.look.as_ref()?,
                    items,
                    checked: None,
                    state: &mut state.menu,
                    on_pick: *on_pick,
                })))
            }
            Extra::Tooltip(words) if state.bubble_at.is_some() => {
                Some(overlay::Element::new(Box::new(Bubble {
                    look: self.look.as_ref()?,
                    words,
                    at: state.bubble_at?,
                })))
            }
            _ => {
                let tree = tree.children.first_mut()?;
                let layout = layout.children().next()?;
                self.content
                    .as_widget_mut()
                    .overlay(tree, layout, renderer, viewport, translation)
            }
        }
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
        if let (Some(tree), Some(layout)) = (tree.children.first(), layout.children().next()) {
            let content = self.content.as_widget();
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, cursor: mouse::Cursor) -> A11yTree {
        let inside = match (tree.children.first(), layout.children().next()) {
            (Some(tree), Some(layout)) => self.content.as_widget().a11y_nodes(layout, tree, cursor),
            _ => A11yTree::default(),
        };
        let state = tree.state.downcast_ref::<State>();
        input::describe(state, &self.extra, inside, layout.bounds())
    }
}

impl<'a, Message: 'a> From<Hover<'a, Message>> for Element<'a, Message> {
    fn from(hover: Hover<'a, Message>) -> Self {
        Element::new(hover)
    }
}
