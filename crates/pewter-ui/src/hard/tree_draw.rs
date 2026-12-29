// How the tree list looks and what a screen reader is told about its rows.

use iced::{Point, Rectangle, Renderer};
use iced_accessibility::accesskit::{Action, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::metrics;

use super::input::INDENT;
use super::{State, TreeList, TreeRow};
use crate::direction;
use crate::hard::menu_list::words_in;
use crate::hard::paint;

fn bounds(area: Rectangle) -> Rect {
    Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    )
}

/// A small triangle, pointing down when open and right when closed.
fn triangle(renderer: &mut Renderer, middle: Point, open: bool, ink: iced::Color) {
    let square = Rectangle::new(
        Point::new(middle.x - 4.0, middle.y - 4.0),
        iced::Size::new(8.0, 8.0),
    );
    for step in 0..4u8 {
        let long = f32::from(3 - step) * 2.0 + 1.0;
        let along = f32::from(step);
        let line = if open {
            Rectangle {
                x: (middle.x - long / 2.0).floor(),
                y: (middle.y - 2.0).floor() + along,
                width: long,
                height: 1.0,
            }
        } else {
            Rectangle {
                x: (middle.x - 2.0).floor() + along,
                y: (middle.y - long / 2.0).floor(),
                width: 1.0,
                height: long,
            }
        };
        paint::fill(renderer, direction::flip(line, square), ink);
    }
}

impl<Message> TreeList<Message> {
    fn row(&self, renderer: &mut Renderer, index: usize, row: &TreeRow, area: Rectangle) {
        let colors = self.look.colors;
        let picked = self.picked == index;
        if picked {
            paint::fill(renderer, area, paint::color(colors.accent));
        }
        let ink = paint::color(if picked {
            colors.accent_text
        } else {
            colors.ink
        });
        let left = area.x + f32::from(row.depth) * INDENT;
        if let Some(open) = row.open {
            let middle = Point::new(left + INDENT / 2.0, area.center_y());
            triangle(renderer, direction::point(middle, area), open, ink);
        }
        let at = Point::new(left + INDENT + 2.0, area.center_y());
        let room = match self.columns.list.first() {
            Some(first) => first.width - (at.x - area.x),
            None => area.width - (at.x - area.x),
        };
        let at = direction::point(at, area);
        words_in(renderer, &self.look, &row.name, at, ink, room);
        for (index, cell) in row.cells.iter().enumerate() {
            let column = self.columns.heading(area, index + 1);
            let at = Point::new(column.x + 6.0, area.center_y());
            let at = direction::point(at, column);
            words_in(renderer, &self.look, cell, at, ink, column.width - 8.0);
        }
    }

    pub(super) fn paint(
        &self,
        renderer: &mut Renderer,
        focused: bool,
        pointer: Option<Point>,
        area: Rectangle,
    ) {
        let colors = self.look.colors;
        let edge = if focused { colors.accent } else { colors.edge };
        let paper = paint::color(colors.paper);
        paint::rounded(renderer, area, 0.0, paper, Some(paint::color(edge)));
        for (index, row) in self.rows.iter().enumerate() {
            let spot = self.row_area(area, index);
            if index != self.picked {
                paint::hovered_row(renderer, &self.look, spot, pointer);
            }
            self.row(renderer, index, row, spot);
        }
        self.columns.draw(renderer, &self.look, pointer, area);
    }

    pub(super) fn describe(&self, state: &State, area: Rectangle) -> A11yTree {
        let mut items = Vec::new();
        for (index, (row, id)) in self.rows.iter().zip(&state.ids).enumerate() {
            let mut node = Node::new(Role::TreeItem);
            // A screen reader hears the whole row, name first.
            let mut label = row.name.clone();
            for cell in &row.cells {
                label = format!("{label}, {cell}");
            }
            node.set_label(label);
            node.set_bounds(bounds(self.row_area(area, index)));
            node.set_selected(self.picked == index);
            node.set_level(usize::from(row.depth) + 1);
            node.add_action(Action::Click);
            if let Some(open) = row.open {
                node.set_expanded(open);
                node.add_action(if open {
                    Action::Collapse
                } else {
                    Action::Expand
                });
            }
            let item = A11yNode::new(node, id.clone());
            items.push(A11yTree::node_with_child_tree(item, A11yTree::default()));
        }
        let mut node = Node::new(Role::Tree);
        node.set_label(self.name.clone());
        node.set_bounds(bounds(Rectangle {
            height: self.columns.height() + self.rows.len() as f32 * metrics::LIST_ROW + 2.0,
            ..area
        }));
        node.add_action(Action::Focus);
        let tree = A11yNode::new(node, state.memory.id.clone());
        let headings = self.columns.describe(&state.heading_ids, area);
        let rows = A11yTree::join(items.into_iter());
        let inside = A11yTree::join([headings, rows].into_iter());
        A11yTree::node_with_child_tree(tree, inside)
    }
}
