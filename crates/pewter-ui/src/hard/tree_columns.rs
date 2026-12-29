// The headings over a tree list's columns. Click one to sort by it, click
// again to reverse, and drag its right edge to make it wider or narrower.
//
// From the keyboard, with the tree focused: Ctrl and a number sorts by that
// column, and Ctrl+Shift+Left or Right resizes the sorted one.
//
// The app owns the widths and the order, and does the sorting itself. All of
// this only asks.

use iced::keyboard::{self, key};
use iced::{Point, Rectangle, Renderer};
use iced_accessibility::accesskit::{Action, Node, Rect, Role, SortDirection};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::{Look, metrics};

use super::menu_list::words_in;
use super::paint;
use super::tree_list::TreeAsk;
use crate::direction::{self, right_to_left};

/// No column can be made narrower than this.
const NARROWEST: f32 = 30.0;
/// How near a column's right edge the mouse must be to resize it.
const GRAB: f32 = 4.0;
/// How far one key press resizes.
const STEP: f32 = 10.0;

#[derive(Debug, Clone)]
pub struct Column {
    pub title: String,
    pub width: f32,
}

/// The columns of one tree, and which one it is sorted by.
#[derive(Debug, Clone, Default)]
pub struct Columns {
    pub list: Vec<Column>,
    /// The column number, and whether the smallest is first.
    pub sorted: (usize, bool),
}

impl Columns {
    /// How much room the headings take above the rows.
    pub fn height(&self) -> f32 {
        if self.list.is_empty() {
            0.0
        } else {
            metrics::HEADER_LINE_HEIGHT
        }
    }

    pub fn width(&self) -> f32 {
        self.list.iter().map(|column| column.width).sum()
    }

    /// Where heading number `index` is, in a tree at `area`.
    pub fn heading(&self, area: Rectangle, index: usize) -> Rectangle {
        let before: f32 = self.list.iter().take(index).map(|c| c.width).sum();
        let heading = Rectangle {
            x: area.x + before,
            width: self.list.get(index).map_or(0.0, |column| column.width),
            height: self.height(),
            ..area
        };
        direction::flip(heading, area)
    }

    /// The column whose right edge is under `point`.
    pub fn edge_at(&self, area: Rectangle, point: Point) -> Option<usize> {
        (0..self.list.len()).find(|index| {
            let heading = self.heading(area, *index);
            // The edge that moves is the one away from where reading starts.
            let right = if right_to_left() {
                heading.x
            } else {
                heading.x + heading.width
            };
            point.y < area.y + self.height() && (point.x - right).abs() <= GRAB
        })
    }

    /// Sorting by a heading: the same one again turns the order around.
    pub fn sort_by(&self, index: usize) -> TreeAsk {
        let (column, smallest_first) = self.sorted;
        TreeAsk::Sort(index, column != index || !smallest_first)
    }

    pub fn resize(&self, index: usize, width: f32) -> TreeAsk {
        TreeAsk::Resize(index, width.max(NARROWEST).round())
    }

    /// What a key held with Ctrl asks for.
    pub fn key_press(
        &self,
        pressed: &keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Option<TreeAsk> {
        if !modifiers.control() || self.list.is_empty() {
            return None;
        }
        let (sorted, _) = self.sorted;
        let width = self.list.get(sorted)?.width;
        match pressed {
            keyboard::Key::Named(key::Named::ArrowLeft) if modifiers.shift() => {
                let step = if right_to_left() { STEP } else { -STEP };
                Some(self.resize(sorted, width + step))
            }
            keyboard::Key::Named(key::Named::ArrowRight) if modifiers.shift() => {
                let step = if right_to_left() { -STEP } else { STEP };
                Some(self.resize(sorted, width + step))
            }
            keyboard::Key::Character(typed) => {
                let number: usize = typed.parse().ok()?;
                let index = number.checked_sub(1)?;
                (index < self.list.len()).then(|| self.sort_by(index))
            }
            _ => None,
        }
    }

    pub fn draw(
        &self,
        renderer: &mut Renderer,
        look: &Look,
        pointer: Option<Point>,
        area: Rectangle,
    ) {
        let colors = look.colors;
        let edge = paint::color(colors.edge);
        for (index, column) in self.list.iter().enumerate() {
            let heading = self.heading(area, index);
            let sorted = self.sorted.0 == index;
            let over = pointer.is_some_and(|point| heading.contains(point));
            let face = paint::raised_face(look, over, sorted);
            paint::rounded(renderer, heading, 0.0, face, Some(edge));
            let at = Point::new(heading.x + 6.0, heading.center_y());
            let ink = paint::color(colors.ink);
            let start = direction::point(at, heading);
            words_in(
                renderer,
                look,
                &column.title,
                start,
                ink,
                heading.width - 18.0,
            );
            if sorted {
                let middle = Point::new(heading.x + heading.width - 8.0, heading.center_y());
                let middle = direction::point(middle, heading);
                sort_mark(renderer, middle, self.sorted.1, ink);
            }
        }
    }

    /// One screen reader node for each heading.
    pub fn describe(&self, ids: &[iced::advanced::widget::Id], area: Rectangle) -> A11yTree {
        let headings = self.list.iter().zip(ids).enumerate();
        A11yTree::join(headings.map(|(index, (column, id))| {
            let area = self.heading(area, index);
            let mut node = Node::new(Role::ColumnHeader);
            node.set_label(column.title.clone());
            node.set_bounds(Rect::new(
                f64::from(area.x),
                f64::from(area.y),
                f64::from(area.x + area.width),
                f64::from(area.y + area.height),
            ));
            if self.sorted.0 == index {
                node.set_sort_direction(if self.sorted.1 {
                    SortDirection::Ascending
                } else {
                    SortDirection::Descending
                });
            }
            node.add_action(Action::Click);
            let node = A11yNode::new(node, id.clone());
            A11yTree::node_with_child_tree(node, A11yTree::default())
        }))
    }
}

/// A small triangle that points up when the smallest is first.
fn sort_mark(renderer: &mut Renderer, middle: Point, up: bool, ink: iced::Color) {
    for row in 0..4u8 {
        let width = f32::from(if up { row } else { 3 - row }) * 2.0 + 1.0;
        let line = Rectangle {
            x: (middle.x - width / 2.0).floor(),
            y: (middle.y - 2.0).floor() + f32::from(row),
            width,
            height: 1.0,
        };
        paint::fill(renderer, line, ink);
    }
}
