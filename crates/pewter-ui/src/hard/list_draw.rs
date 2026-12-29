// How a list looks, and what a screen reader is told about it. list.rs calls
// this.

use iced::advanced::layout;
use iced::advanced::widget::Tree;
use iced::widget::text;
use iced::{Element, Point, Rectangle, Renderer, Size};
use iced_accessibility::accesskit::{Action, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::{Look, metrics};

use super::{EDGE, State, WIDTH, row_area};
use crate::direction;
use crate::fonts;
use crate::hard::paint;

/// Space between a row's left side and its words.
const INDENT: f32 = 6.0;

/// One text element for each row. The picked row's words are a different color.
pub fn words<'a, Message: 'a>(
    look: &Look,
    rows: &[&str],
    picked: usize,
) -> Vec<Element<'a, Message>> {
    let style = fonts::body(look);
    let mut words = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let color = if index == picked {
            look.colors.accent_text
        } else {
            look.colors.ink
        };
        let element = text(row.to_string())
            .font(style.font)
            .size(style.size)
            .color(paint::color(color));
        words.push(element.into());
    }
    words
}

/// Gives the list its size and puts each row's words in the middle of the row.
pub fn arrange<Message>(
    words: &mut [Element<'_, Message>],
    trees: &mut [Tree],
    renderer: &Renderer,
    limits: &layout::Limits,
) -> layout::Node {
    let height = words.len() as f32 * metrics::LIST_ROW + EDGE * 2.0;
    let mut placed = Vec::new();
    for (index, (word, tree)) in words.iter_mut().zip(trees).enumerate() {
        let node = word.as_widget_mut().layout(tree, renderer, &limits.loose());
        let row = row_area(
            Rectangle::new(Point::ORIGIN, Size::new(WIDTH, height)),
            index,
        );
        let top = row.y + (row.height - node.size().height) / 2.0;
        let left = direction::start(INDENT, node.size().width, row.width);
        placed.push(node.move_to(Point::new(row.x + left, top.round())));
    }
    layout::Node::with_children(Size::new(WIDTH, height), placed)
}

/// The paper, the outline, and the bar behind the picked row.
pub fn frame(
    renderer: &mut Renderer,
    look: &Look,
    (picked, rows): (usize, usize),
    focused: bool,
    pointer: Option<Point>,
    area: Rectangle,
) {
    let colors = look.colors;
    let edge = if focused { colors.accent } else { colors.edge };
    paint::rounded(
        renderer,
        area,
        0.0,
        paint::color(colors.paper),
        Some(paint::color(edge)),
    );
    for index in (0..rows).filter(|index| *index != picked) {
        paint::hovered_row(renderer, look, row_area(area, index), pointer);
    }
    let bar = row_area(area, picked);
    if bar.y + bar.height <= area.y + area.height {
        paint::fill(renderer, bar, paint::color(colors.accent));
    }
}

fn bounds(area: Rectangle) -> Rect {
    Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    )
}

pub fn describe(
    name: &str,
    rows: &[String],
    picked: usize,
    state: &State,
    area: Rectangle,
) -> A11yTree {
    let mut items = Vec::new();
    for (index, (row, id)) in rows.iter().zip(&state.rows).enumerate() {
        let mut node = Node::new(Role::ListBoxOption);
        node.set_label(row.clone());
        node.set_bounds(bounds(row_area(area, index)));
        node.set_selected(index == picked);
        node.add_action(Action::Click);
        let item = A11yNode::new(node, id.clone());
        items.push(A11yTree::node_with_child_tree(item, A11yTree::default()));
    }
    let mut list = Node::new(Role::ListBox);
    list.set_label(name.to_string());
    list.set_bounds(bounds(area));
    list.add_action(Action::Focus);
    let list = A11yNode::new(list, state.memory.id.clone());
    A11yTree::node_with_child_tree(list, A11yTree::join(items.into_iter()))
}
