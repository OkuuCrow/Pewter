// How toolbars, status lines, alerts, and sheets look, and what a screen reader
// is told they are. frame.rs calls this.

use iced::{Rectangle, Renderer};
use iced_accessibility::accesskit::{Node, Rect, Role};
use pewter_theme::Look;

use super::Kind;
use crate::hard::paint;

pub fn frame(renderer: &mut Renderer, look: &Look, kind: Kind, area: Rectangle) {
    let colors = look.colors;
    let face = paint::color(colors.face);
    let edge = paint::color(colors.edge);
    let line = |y| Rectangle {
        y,
        height: 1.0,
        ..area
    };
    match kind {
        // A strip is set off by one dark line on the side facing the window.
        Kind::Toolbar => {
            paint::fill(renderer, area, face);
            paint::fill(renderer, line(area.y), paint::color(colors.hi));
            paint::fill(renderer, line(area.y + area.height - 1.0), edge);
        }
        Kind::StatusLine => {
            paint::fill(renderer, area, face);
            paint::fill(renderer, line(area.y), edge);
        }
        Kind::Alert => dialog(renderer, look, area),
        Kind::Sheet => {
            dialog(renderer, look, area);
            // Joined to the window above it: a heavier line across the top.
            let top = Rectangle {
                height: 3.0,
                ..line(area.y)
            };
            paint::fill(renderer, top, edge);
        }
    }
}

/// A box with a hard shadow, the way Pewter's windows cast theirs.
fn dialog(renderer: &mut Renderer, look: &Look, area: Rectangle) {
    let colors = look.colors;
    let edge = paint::color(colors.edge);
    let shadow = Rectangle {
        x: area.x + f32::from(look.shape.shadow_right),
        y: area.y + f32::from(look.shape.shadow_down),
        ..area
    };
    paint::fill(renderer, shadow, edge);
    paint::rounded(renderer, area, 0.0, paint::color(colors.face), Some(edge));
    let (hi, lo) = (paint::color(colors.hi), paint::color(colors.lo));
    paint::bevel(renderer, paint::shrink(area, 1.0), 0.0, hi, lo);
}

pub fn describe(kind: Kind, name: &str, area: Rectangle) -> Node {
    let role = match kind {
        Kind::Toolbar => Role::Toolbar,
        Kind::StatusLine => Role::Status,
        Kind::Alert => Role::AlertDialog,
        Kind::Sheet => Role::Dialog,
    };
    let mut node = Node::new(role);
    node.set_label(name.to_string());
    node.set_bounds(Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    ));
    node
}
