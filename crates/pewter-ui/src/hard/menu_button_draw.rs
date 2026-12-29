// How a menu button looks and what a screen reader is told about it.

use iced::advanced::Layout;
use iced::advanced::widget::Id;
use iced::{Point, Rectangle, Renderer};
use iced_accessibility::accesskit::{Action, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::{Look, metrics};

use crate::direction;
use crate::hard::menu_list::words;
use crate::hard::paint;

pub fn button(
    renderer: &mut Renderer,
    look: &Look,
    shown: &str,
    (focused, hover, open): (bool, bool, bool),
    area: Rectangle,
) {
    let colors = look.colors;
    let edge = paint::color(if focused { colors.accent } else { colors.edge });
    let face = paint::raised_face(look, hover, open);
    paint::rounded(renderer, area, metrics::BUTTON_CORNER, face, Some(edge));
    let (hi, lo) = (paint::color(colors.hi), paint::color(colors.lo));
    paint::bevel(renderer, paint::shrink(area, 1.0), 2.0, hi, lo);
    let ink = paint::color(colors.ink);
    let at = Point::new(area.x + 10.0, area.center_y());
    words(renderer, look, shown, direction::point(at, area), ink);
    // A small arrow at the right end says "there is a menu here".
    for row in 0..4u8 {
        let width = f32::from(3 - row) * 2.0 + 1.0;
        let line = Rectangle {
            x: (area.x + area.width - 13.0 - width / 2.0).floor(),
            y: (area.center_y() - 2.0).floor() + f32::from(row),
            width,
            height: 1.0,
        };
        paint::fill(renderer, direction::flip(line, area), ink);
    }
}

pub fn describe(name: &str, shown: &str, id: Id, layout: Layout<'_>) -> A11yTree {
    let area = layout.bounds();
    let mut node = Node::new(Role::ComboBox);
    node.set_label(name.to_string());
    node.set_value(shown.to_string());
    node.set_bounds(Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    ));
    node.add_action(Action::Focus);
    node.add_action(Action::Click);
    A11yTree::node_with_child_tree(A11yNode::new(node, id), A11yTree::default())
}
