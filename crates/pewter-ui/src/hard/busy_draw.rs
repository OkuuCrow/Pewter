// How the busy bar and the spinner look. busy.rs calls this.

use crate::direction;
use iced::{Rectangle, Renderer};
use pewter_theme::Look;

use crate::hard::paint;

/// Width of one stripe and the gap after it.
const STRIPE_PERIOD: u32 = 12;
/// The eight places of the spinner's dots, clockwise from the top.
const DOTS: [(f32, f32); 8] = [
    (6.0, 0.0),
    (10.0, 2.0),
    (12.0, 6.0),
    (10.0, 10.0),
    (6.0, 12.0),
    (2.0, 10.0),
    (0.0, 6.0),
    (2.0, 2.0),
];

pub fn stripes(renderer: &mut Renderer, look: &Look, step: u32, area: Rectangle) {
    let colors = look.colors;
    let edge = paint::color(colors.edge);
    paint::rounded(
        renderer,
        area,
        0.0,
        paint::color(colors.accent_light),
        Some(edge),
    );
    let inside = paint::shrink(area, 1.0);
    let width = inside.width as i32;
    let height = inside.height as i32;
    let stripe = paint::color(colors.accent);
    // One short line per row, each shifted one pixel, makes a slanted stripe.
    //
    // Every frame must draw the same number of pieces. The toolkit compares a
    // frame with the last one piece by piece, in order, so one piece more or
    // less makes everything drawn after it look changed, and the whole window
    // is repainted. A piece that would fall outside is drawn see-through.
    let pieces = width / STRIPE_PERIOD as i32 + 2;
    for row in 0..height {
        let shift = ((step * 2 + row as u32) % STRIPE_PERIOD) as i32;
        for piece in 0..pieces {
            let left = shift + (piece - 1) * STRIPE_PERIOD as i32;
            let start = left.max(0);
            let end = (left + STRIPE_PERIOD as i32 / 2).min(width);
            let line = Rectangle {
                x: inside.x + start.min(width - 1) as f32,
                y: inside.y + row as f32,
                width: (end - start).max(1) as f32,
                height: 1.0,
            };
            let color = if end > start {
                stripe
            } else {
                iced::Color::TRANSPARENT
            };
            paint::fill(renderer, direction::flip(line, inside), color);
        }
    }
}

pub fn spinner(renderer: &mut Renderer, look: &Look, step: u32, area: Rectangle) {
    let lead = (step % 8) as usize;
    for (index, (x, y)) in DOTS.iter().enumerate() {
        // How many steps ago the leading dot was here.
        let age = (lead + 8 - index) % 8;
        let color = match age {
            0 => look.colors.ink,
            1 | 2 => look.colors.dim,
            _ => look.disabled_ink(),
        };
        let dot = Rectangle {
            x: area.x + x,
            y: area.y + y,
            width: 4.0,
            height: 4.0,
        };
        paint::rounded(renderer, dot, 2.0, paint::color(color), None);
    }
}
