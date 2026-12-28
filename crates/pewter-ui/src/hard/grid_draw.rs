// How the grid looks and what a screen reader is told about each square.

use iced::advanced::text;
use iced::advanced::text::Renderer as _;
use iced::{Point, Rectangle, Renderer, Size, alignment};
use iced_accessibility::accesskit::{Action, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::metrics;

use super::{Cell, Grid, State};
use crate::fonts;
use crate::hard::{glyph_draw, paint};

fn bounds(area: Rectangle) -> Rect {
    Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    )
}

fn name_of(cell: &Cell) -> Option<String> {
    match cell {
        Cell::Icon { name, .. } | Cell::Swatch { name, .. } => Some(name.clone()),
        Cell::Day(day) => Some(day.to_string()),
        Cell::Heading(_) | Cell::Blank => None,
    }
}

impl<Message> Grid<Message> {
    /// One line of words with its middle at `at`.
    fn words(&self, renderer: &mut Renderer, words: String, at: Point, ink: iced::Color) {
        let style = fonts::body(&self.look);
        let line = text::Text {
            content: words,
            // The box must have a real width. With an endless one the toolkit
            // cannot work out which pixels to repaint, and old words linger.
            bounds: Size::new(self.cell_size().width, metrics::MENU_ITEM_HEIGHT),
            size: style.size.into(),
            line_height: text::LineHeight::default(),
            font: style.font,
            align_x: text::Alignment::Center,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
            ellipsize: text::Ellipsize::default(),
        };
        let width = self.cell_size().width;
        let clip = Rectangle::new(
            Point::new(at.x - width / 2.0, at.y - metrics::MENU_ITEM_HEIGHT / 2.0),
            Size::new(width, metrics::MENU_ITEM_HEIGHT),
        );
        renderer.fill_text(line, at, ink, clip);
    }

    fn square(&self, renderer: &mut Renderer, index: usize, cell: &Cell, area: Rectangle) {
        let colors = self.look.colors;
        let picked = self.is_picked(index);
        let ink = paint::color(if picked {
            colors.accent_text
        } else {
            colors.ink
        });
        let accent = paint::color(colors.accent);
        match cell {
            Cell::Blank => {}
            Cell::Heading(words) => {
                let at = Point::new(area.center_x(), area.center_y());
                let dim = paint::color(colors.dim);
                self.words(renderer, words.to_string(), at, dim);
            }
            Cell::Day(day) => {
                if picked {
                    paint::fill(renderer, area, accent);
                }
                let at = Point::new(area.center_x(), area.center_y());
                self.words(renderer, day.to_string(), at, ink);
            }
            Cell::Icon { glyph, name } => {
                if picked {
                    paint::fill(renderer, paint::shrink(area, 2.0), accent);
                }
                let picture = Rectangle {
                    y: area.y + 4.0,
                    height: 16.0,
                    ..area
                };
                glyph_draw::draw(renderer, glyph, picture, ink);
                let at = Point::new(area.center_x(), area.y + 29.0);
                self.words(renderer, name.clone(), at, ink);
            }
            Cell::Swatch { color, .. } => {
                // The picked color gets a ring, since filling would hide it.
                if picked {
                    paint::fill(renderer, area, accent);
                    // A gap of paper, so the ring shows around any color.
                    let gap = paint::shrink(area, 2.0);
                    paint::fill(renderer, gap, paint::color(colors.paper));
                }
                let edge = paint::color(colors.edge);
                let patch = paint::shrink(area, 3.0);
                paint::rounded(renderer, patch, 0.0, paint::color(*color), Some(edge));
            }
        }
    }

    pub(super) fn paint(&self, renderer: &mut Renderer, focused: bool, area: Rectangle) {
        let colors = self.look.colors;
        let edge = if focused {
            colors.accent
        } else {
            self.look.frame_ink()
        };
        let frame = paint::shrink(area, -1.0);
        let paper = paint::color(colors.paper);
        paint::rounded(renderer, frame, 0.0, paper, Some(paint::color(edge)));
        for (index, cell) in self.cells.iter().enumerate() {
            self.square(
                renderer,
                index,
                cell,
                self.cell_area(area.position(), index),
            );
        }
    }

    pub(super) fn describe(&self, state: &State, area: Rectangle) -> A11yTree {
        let mut items = Vec::new();
        for (index, (cell, id)) in self.cells.iter().zip(&state.ids).enumerate() {
            let Some(name) = name_of(cell) else {
                continue;
            };
            let mut node = Node::new(Role::ListBoxOption);
            node.set_label(name);
            node.set_bounds(bounds(self.cell_area(area.position(), index)));
            node.set_selected(self.picked == Some(index));
            node.add_action(Action::Click);
            let item = A11yNode::new(node, id.clone());
            items.push(A11yTree::node_with_child_tree(item, A11yTree::default()));
        }
        let mut node = Node::new(Role::ListBox);
        node.set_label(self.name.clone());
        node.set_bounds(bounds(area));
        node.add_action(Action::Focus);
        let grid = A11yNode::new(node, state.memory.id.clone());
        A11yTree::node_with_child_tree(grid, A11yTree::join(items.into_iter()))
    }
}
