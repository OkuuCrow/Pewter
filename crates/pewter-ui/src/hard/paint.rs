// Small drawing helpers that follow Pewter's drawing rules:
// light comes from the top left, lines are one pixel, and nothing is blurred.
//
// A "quad" is the toolkit's word for a filled rectangle. Everything here is
// built out of quads.

use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::border::Radius;
use iced::{Border, Color, Point, Rectangle, Renderer};
use pewter_theme::{Color as ThemeColor, Look};

/// Turns a color from a look file into the toolkit's kind of color.
pub fn color(value: ThemeColor) -> Color {
    Color::from_rgb8(value.red, value.green, value.blue)
}

/// Makes `area` smaller by `amount` on every side.
pub fn shrink(area: Rectangle, amount: f32) -> Rectangle {
    Rectangle {
        x: area.x + amount,
        y: area.y + amount,
        width: (area.width - amount * 2.0).max(0.0),
        height: (area.height - amount * 2.0).max(0.0),
    }
}

pub fn fill(renderer: &mut Renderer, area: Rectangle, fill_color: Color) {
    rounded(renderer, area, 0.0, fill_color, None);
}

/// A filled box with optional corners and a one pixel outline.
pub fn rounded(
    renderer: &mut Renderer,
    area: Rectangle,
    radius: f32,
    fill_color: Color,
    outline: Option<Color>,
) {
    shaped(renderer, area, radius.into(), fill_color, outline);
}

/// Like `rounded`, with a different radius for each corner.
pub fn shaped(
    renderer: &mut Renderer,
    area: Rectangle,
    radius: Radius,
    fill_color: Color,
    outline: Option<Color>,
) {
    let border = Border {
        color: outline.unwrap_or(Color::TRANSPARENT),
        width: if outline.is_some() { 1.0 } else { 0.0 },
        radius,
    };
    let quad = Quad {
        bounds: area,
        border,
        snap: true,
        ..Quad::default()
    };
    renderer.fill_quad(quad, fill_color);
}

/// The one pixel light and dark lines just inside an edge. `inset` keeps the
/// lines clear of rounded corners.
pub fn bevel(
    renderer: &mut Renderer,
    area: Rectangle,
    inset: f32,
    top_left: Color,
    bottom_right: Color,
) {
    let line = |x, y, width, height| Rectangle {
        x,
        y,
        width,
        height,
    };
    let across = (area.width - inset * 2.0).max(0.0);
    let down = (area.height - inset * 2.0).max(0.0);
    let right = area.x + area.width - 1.0;
    let bottom = area.y + area.height - 1.0;
    fill(
        renderer,
        line(area.x + inset, area.y, across, 1.0),
        top_left,
    );
    fill(renderer, line(area.x, area.y + inset, 1.0, down), top_left);
    fill(
        renderer,
        line(area.x + inset, bottom, across, 1.0),
        bottom_right,
    );
    fill(
        renderer,
        line(right, area.y + inset, 1.0, down),
        bottom_right,
    );
}

/// The gray of a raised part: lighter under the mouse, darker while pressed.
pub fn raised_face(look: &Look, hover: bool, pressed: bool) -> Color {
    if pressed {
        color(look.colors.face2)
    } else if hover {
        color(look.colors.face.mix(look.colors.hi, 0.6))
    } else {
        color(look.colors.face)
    }
}

/// A faint bar behind the row the mouse is on, on white paper.
pub fn hovered_row(renderer: &mut Renderer, look: &Look, area: Rectangle, pointer: Option<Point>) {
    // Drawn either way, so the number of pieces does not change.
    let shade = if pointer.is_some_and(|point| area.contains(point)) {
        color(look.colors.face.mix(look.colors.paper, 0.4))
    } else {
        Color::TRANSPARENT
    };
    fill(renderer, area, shade);
}
