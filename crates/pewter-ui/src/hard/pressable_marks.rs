// The small marks beside words: checkbox, radio button, and disclosure
// triangle. pressable_draw.rs calls these.

use iced::{Rectangle, Renderer};
use pewter_theme::{Look, metrics};

use super::Shown;
use crate::direction;
use crate::hard::paint;
use crate::hard::pressable::Check;

/// The square or circle at the left of a checkbox or radio.
fn mark_area(area: Rectangle) -> Rectangle {
    let square = Rectangle {
        x: area.x,
        y: (area.y + (area.height - metrics::CHECKBOX) / 2.0).round(),
        width: metrics::CHECKBOX,
        height: metrics::CHECKBOX,
    };
    direction::flip(square, area)
}

fn mark_fill(look: &Look, shown: Shown) -> iced::Color {
    let colors = look.colors;
    if shown.pressed {
        paint::color(colors.face2)
    } else if shown.enabled {
        paint::color(colors.paper)
    } else {
        paint::color(colors.face)
    }
}

fn mark_outline(look: &Look, shown: Shown) -> iced::Color {
    let colors = look.colors;
    let wanted = if shown.focused {
        colors.accent
    } else if shown.enabled {
        colors.edge
    } else {
        look.disabled_ink()
    };
    paint::color(wanted)
}

pub fn checkbox(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle, check: Check) {
    let square = mark_area(area);
    paint::rounded(
        renderer,
        square,
        0.0,
        mark_fill(look, shown),
        Some(mark_outline(look, shown)),
    );
    if shown.focused {
        let ring = paint::shrink(square, -2.0);
        let color = paint::color(look.colors.accent);
        paint::bevel(renderer, ring, 0.0, color, color);
    }
    let ink = paint::color(if shown.enabled {
        look.colors.ink
    } else {
        look.disabled_ink()
    });
    let dot = |x: f32, y: f32| Rectangle {
        x: square.x + x,
        y: square.y + y,
        width: 2.0,
        height: 3.0,
    };
    match check {
        Check::Off => {}
        Check::Mixed => {
            let dash = Rectangle {
                x: square.x + 3.0,
                y: square.y + 5.5,
                width: 7.0,
                height: 2.0,
            };
            paint::fill(renderer, dash, ink);
        }
        Check::On => {
            // A tick made of small steps, so it stays crisp.
            let steps = [
                (2.0, 5.0),
                (3.0, 6.0),
                (4.0, 7.0),
                (5.0, 6.0),
                (6.0, 5.0),
                (7.0, 4.0),
                (8.0, 3.0),
                (9.0, 2.0),
            ];
            for (x, y) in steps {
                paint::fill(renderer, dot(x, y), ink);
            }
        }
    }
}

pub fn radio(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle, picked: bool) {
    let circle = mark_area(area);
    let round = metrics::CHECKBOX / 2.0;
    paint::rounded(
        renderer,
        circle,
        round,
        mark_fill(look, shown),
        Some(mark_outline(look, shown)),
    );
    if picked {
        let dot = paint::shrink(circle, 3.0);
        let color = if shown.enabled {
            look.colors.accent
        } else {
            look.disabled_ink()
        };
        paint::rounded(renderer, dot, round, paint::color(color), None);
    }
}

/// Points right when closed and down when open.
pub fn triangle(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle, open: bool) {
    let square = mark_area(area);
    let ink = paint::color(if shown.focused {
        look.colors.accent
    } else if shown.enabled {
        look.colors.ink
    } else {
        look.disabled_ink()
    });
    // Built from one pixel lines, each two shorter than the one before.
    for line in 0..5u8 {
        let offset = f32::from(line);
        let length = 9.0 - offset * 2.0;
        let part = if open {
            Rectangle {
                x: square.x + 2.0 + offset,
                y: square.y + 4.0 + offset,
                width: length,
                height: 1.0,
            }
        } else {
            Rectangle {
                x: square.x + 4.0 + offset,
                y: square.y + 2.0 + offset,
                width: 1.0,
                height: length,
            }
        };
        // A closed triangle points the way the words read.
        paint::fill(renderer, direction::flip(part, square), ink);
    }
}
