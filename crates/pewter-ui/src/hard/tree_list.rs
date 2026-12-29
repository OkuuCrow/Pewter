// A list where some rows hold others, like folders. A triangle beside such a
// row opens and closes it.
//
// The app owns everything: which row is picked and which are open. It passes
// only the rows that can be seen, each with how deep it is, and gets a message
// asking to pick a row or to open or close one.
//
// Keys: Up and Down move, Right opens, Left closes, Home and End jump. Input
// handling is in tree_input.rs and drawing is in tree_draw.rs.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::A11yTree;
use pewter_theme::{Look, metrics};

use super::memory::Memory;
use super::tree_columns::Columns;

#[path = "tree_draw.rs"]
mod draw;
#[path = "tree_input.rs"]
mod input;

const WIDTH: f32 = 220.0;

/// One row that can be seen.
#[derive(Debug, Clone)]
pub struct TreeRow {
    pub name: String,
    /// How many rows it is inside. Top rows are 0.
    pub depth: u8,
    /// `None` for a row that holds nothing, else whether it is open.
    pub open: Option<bool>,
    /// The words for the columns after the first. Empty without columns.
    pub cells: Vec<String>,
}

/// What the tree asks the app to do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TreeAsk {
    Pick(usize),
    /// Open the row if it is closed, or close it if it is open.
    Toggle(usize),
    /// Sort by this column, smallest first if true.
    Sort(usize, bool),
    /// Make this column this wide.
    Resize(usize, f32),
}

pub struct State {
    pub memory: Memory,
    pub ids: Vec<Id>,
    pub heading_ids: Vec<Id>,
    /// The column whose edge is being dragged.
    pub resizing: Option<usize>,
}

pub struct TreeList<Message> {
    look: Look,
    name: String,
    rows: Vec<TreeRow>,
    picked: usize,
    columns: Columns,
    on_ask: fn(TreeAsk) -> Message,
}

impl<Message> TreeList<Message> {
    pub fn new(
        look: &Look,
        name: &str,
        rows: Vec<TreeRow>,
        picked: usize,
        on_ask: fn(TreeAsk) -> Message,
    ) -> Self {
        TreeList {
            look: look.clone(),
            name: name.to_string(),
            rows,
            picked,
            columns: Columns::default(),
            on_ask,
        }
    }

    /// Gives the tree columns with headings. The first holds the names.
    pub fn columns(mut self, columns: Columns) -> Self {
        self.columns = columns;
        self
    }

    /// Where row number `index` is, inside a tree at `area`.
    fn row_area(&self, area: Rectangle, index: usize) -> Rectangle {
        let top = area.y + self.columns.height() + 1.0;
        Rectangle {
            x: area.x + 1.0,
            y: top + index as f32 * metrics::LIST_ROW,
            width: area.width - 2.0,
            height: metrics::LIST_ROW,
        }
    }

    fn whole(&self) -> Size {
        let width = if self.columns.list.is_empty() {
            WIDTH
        } else {
            self.columns.width()
        };
        let rows = self.rows.len() as f32 * metrics::LIST_ROW + 2.0;
        Size::new(width, self.columns.height() + rows)
    }
}

impl<Message> Widget<Message, Theme, Renderer> for TreeList<Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            memory: Memory::new(),
            ids: self.rows.iter().map(|_| Id::unique()).collect(),
            heading_ids: self.columns.list.iter().map(|_| Id::unique()).collect(),
            resizing: None,
        })
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.ids.resize_with(self.rows.len(), Id::unique);
        let headings = self.columns.list.len();
        state.heading_ids.resize_with(headings, Id::unique);
    }

    fn size(&self) -> Size<Length> {
        let size = self.whole();
        Size::new(Length::Fixed(size.width), Length::Fixed(size.height))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(self.whole())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let memory = &mut tree.state.downcast_mut::<State>().memory;
        let id = memory.id.clone();
        operation.focusable(Some(&id), layout.bounds(), memory);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        if matches!(event, Event::Mouse(_)) {
            shell.request_redraw();
        }
        self.handle(state, event, cursor, layout.bounds(), shell);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
    ) {
        let focused = tree.state.downcast_ref::<State>().memory.focused;
        self.paint(renderer, focused, cursor.position(), layout.bounds());
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let state = tree.state.downcast_ref::<State>();
        self.describe(state, layout.bounds())
    }
}

impl<'a, Message: 'a> From<TreeList<Message>> for Element<'a, Message> {
    fn from(list: TreeList<Message>) -> Self {
        Element::new(list)
    }
}
