// A grid of squares where one is picked: icons in a window, colors in a color
// picker, days in a date picker. Like a list, it is one stop for the Tab key,
// and the arrows move the pick around inside it.
//
// The app owns which square is picked. Input handling is in grid_input.rs and
// drawing and the screen reader part are in grid_draw.rs.

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, mouse};
use iced_accessibility::A11yTree;
use pewter_theme::{Color, Look};

use super::memory::Memory;
use crate::direction::right_to_left;

#[path = "grid_draw.rs"]
mod draw;
#[path = "grid_input.rs"]
mod input;

/// What is in one square.
#[derive(Debug, Clone)]
pub enum Cell {
    /// A picture with its name under it.
    Icon {
        glyph: &'static [&'static str],
        name: String,
    },
    /// A patch of color. The name is what a screen reader says.
    Swatch { color: Color, name: String },
    /// A day of the month.
    Day(u8),
    /// Words over a column, which cannot be picked.
    Heading(&'static str),
    /// Nothing, such as the days before the first of a month.
    Blank,
}

/// How many squares can be picked, and what to say when the pick changes.
pub enum Choice<Message> {
    One {
        picked: Option<usize>,
        on_pick: fn(usize) -> Message,
    },
    /// Any number, chosen by dragging a box around them.
    Many {
        picked: Vec<usize>,
        on_pick: fn(Vec<usize>) -> Message,
    },
}

/// What the mouse is in the middle of doing.
#[derive(Debug, Clone, Copy)]
pub enum Drag {
    /// Stretching a selection box from this corner.
    Band { from: Point, to: Point },
    /// Carrying the picked squares.
    Carry { from: Point, to: Point },
}

pub struct State {
    pub drag: Option<Drag>,
    pub memory: Memory,
    /// One ID for each square, so a screen reader can pick by ID.
    pub ids: Vec<Id>,
}

pub struct Grid<Message> {
    look: Look,
    name: String,
    cells: Vec<Cell>,
    columns: usize,
    choice: Choice<Message>,
}

impl Cell {
    pub fn can_be_picked(&self) -> bool {
        !matches!(self, Cell::Blank | Cell::Heading(_))
    }
}

impl<Message> Grid<Message> {
    pub fn new(
        look: &Look,
        name: &str,
        cells: Vec<Cell>,
        columns: usize,
        choice: Choice<Message>,
    ) -> Self {
        Grid {
            look: look.clone(),
            name: name.to_string(),
            cells,
            columns: columns.max(1),
            choice,
        }
    }

    pub fn is_picked(&self, index: usize) -> bool {
        match &self.choice {
            Choice::One { picked, .. } => *picked == Some(index),
            Choice::Many { picked, .. } => picked.contains(&index),
        }
    }

    /// The square the arrow keys move from.
    fn current(&self) -> Option<usize> {
        match &self.choice {
            Choice::One { picked, .. } => *picked,
            Choice::Many { picked, .. } => picked.last().copied(),
        }
    }

    /// The size of one square, chosen by what is in the grid.
    fn cell_size(&self) -> Size {
        match self.cells.iter().find(|cell| cell.can_be_picked()) {
            Some(Cell::Icon { .. }) => Size::new(64.0, 40.0),
            Some(Cell::Swatch { .. }) => Size::new(22.0, 22.0),
            _ => Size::new(28.0, 20.0),
        }
    }

    /// Where square number `index` is, in a grid whose corner is at `origin`.
    fn cell_area(&self, origin: Point, index: usize) -> Rectangle {
        let size = self.cell_size();
        let mut column = index % self.columns;
        if right_to_left() {
            column = self.columns - 1 - column;
        }
        let column = column as f32;
        let row = (index / self.columns) as f32;
        let corner = Point::new(origin.x + column * size.width, origin.y + row * size.height);
        Rectangle::new(corner, size)
    }

    fn whole(&self) -> Size {
        let size = self.cell_size();
        let rows = self.cells.len().div_ceil(self.columns);
        Size::new(size.width * self.columns as f32, size.height * rows as f32)
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Grid<Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            drag: None,
            memory: Memory::new(),
            ids: self.cells.iter().map(|_| Id::unique()).collect(),
        })
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.ids.resize_with(self.cells.len(), Id::unique);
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
        let state = tree.state.downcast_ref::<State>();
        self.paint(renderer, state, cursor.position(), layout.bounds());
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let state = tree.state.downcast_ref::<State>();
        self.describe(state, layout.bounds())
    }
}

impl<'a, Message: 'a> From<Grid<Message>> for Element<'a, Message> {
    fn from(grid: Grid<Message>) -> Self {
        Element::new(grid)
    }
}
