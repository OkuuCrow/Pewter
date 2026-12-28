// How clickable controls are arranged and drawn. Sizes come from
// pewter-theme's metrics and colors from the current look. pressable.rs calls this.

use iced::advanced::layout;
use iced::widget::text;
use iced::{Element, Point, Rectangle, Renderer, Size};
use pewter_theme::{Look, metrics};

use super::{Check, Kind};
use crate::fonts;
use crate::hard::paint;

/// Space between a checkbox or radio and its words.
const MARK_GAP: f32 = 6.0;
/// Extra room a default button needs for its ring.
const RING_SPACE: f32 = metrics::DEFAULT_RING + metrics::DEFAULT_RING_GAP;

/// Which states to draw.
#[derive(Debug, Clone, Copy)]
pub struct Shown {
    pub hover: bool,
    pub pressed: bool,
    pub focused: bool,
    pub enabled: bool,
}

/// The control's name as a text element, grayed out if disabled.
pub fn words<'a, Message: 'a>(
    look: &Look,
    kind: Kind,
    name: &str,
    enabled: bool,
) -> Element<'a, Message> {
    let is_mark = matches!(kind, Kind::Checkbox(_) | Kind::Radio(_));
    let style = if is_mark {
        fonts::body(look)
    } else {
        fonts::heading(look)
    };
    let colors = look.colors;
    let color = if enabled {
        colors.ink
    } else {
        look.disabled_ink()
    };
    text(name.to_string())
        .font(style.font)
        .size(style.size)
        .color(paint::color(color))
        .into()
}

/// Works out the control's size and where the words go inside it.
pub fn arrange(kind: Kind, words: layout::Node) -> layout::Node {
    let text_size = words.size();
    if matches!(kind, Kind::Checkbox(_) | Kind::Radio(_)) {
        let height = text_size.height.max(metrics::CHECKBOX);
        let left = metrics::CHECKBOX + MARK_GAP;
        let size = Size::new(left + text_size.width, height);
        let spot = Point::new(left, (height - text_size.height) / 2.0);
        return layout::Node::with_children(size, vec![words.move_to(spot)]);
    }
    let extra = if kind == Kind::DefaultButton {
        RING_SPACE
    } else {
        0.0
    };
    let width = text_size.width + (metrics::BUTTON_PADDING + extra) * 2.0;
    let height = metrics::BUTTON_HEIGHT + extra * 2.0;
    let spot = Point::new(
        metrics::BUTTON_PADDING + extra,
        (height - text_size.height) / 2.0,
    );
    layout::Node::with_children(Size::new(width, height), vec![words.move_to(spot)])
}

pub fn control(renderer: &mut Renderer, look: &Look, kind: Kind, shown: Shown, area: Rectangle) {
    match kind {
        Kind::Button => button_face(renderer, look, shown, area),
        Kind::DefaultButton => default_button(renderer, look, shown, area),
        Kind::Toggle(on) => {
            let shown = Shown {
                pressed: shown.pressed || on,
                ..shown
            };
            button_face(renderer, look, shown, area);
        }
        Kind::Checkbox(check) => checkbox(renderer, look, shown, area, check),
        Kind::Radio(picked) => radio(renderer, look, shown, area, picked),
    }
}

fn button_face(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle) {
    let colors = look.colors;
    let face = if shown.pressed {
        paint::color(colors.face2)
    } else if shown.hover {
        paint::color(colors.face.mix(colors.hi, 0.4))
    } else {
        paint::color(colors.face)
    };
    let edge = if shown.enabled {
        colors.edge
    } else {
        look.disabled_ink()
    };
    paint::rounded(
        renderer,
        area,
        metrics::BUTTON_CORNER,
        face,
        Some(paint::color(edge)),
    );

    // Raised things are light on the top left. Pressed things flip it.
    let (top_left, bottom_right) = if shown.pressed {
        (colors.lo, colors.hi)
    } else {
        (colors.hi, colors.lo)
    };
    let inside = paint::shrink(area, 1.0);
    paint::bevel(
        renderer,
        inside,
        2.0,
        paint::color(top_left),
        paint::color(bottom_right),
    );

    if shown.focused {
        let ring = paint::shrink(area, 3.0);
        let color = paint::color(colors.accent);
        paint::bevel(renderer, ring, 0.0, color, color);
    }
}

fn default_button(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle) {
    let accent = paint::color(look.colors.accent);
    let face = paint::color(look.colors.face);
    let ring_corner = metrics::BUTTON_CORNER + RING_SPACE;
    paint::rounded(renderer, area, ring_corner, accent, None);
    let gap = paint::shrink(area, metrics::DEFAULT_RING);
    paint::rounded(
        renderer,
        gap,
        ring_corner - metrics::DEFAULT_RING,
        face,
        None,
    );
    button_face(renderer, look, shown, paint::shrink(area, RING_SPACE));
}

/// The square or circle at the left of a checkbox or radio.
fn mark_area(area: Rectangle) -> Rectangle {
    Rectangle {
        x: area.x,
        y: (area.y + (area.height - metrics::CHECKBOX) / 2.0).round(),
        width: metrics::CHECKBOX,
        height: metrics::CHECKBOX,
    }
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

fn checkbox(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle, check: Check) {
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

fn radio(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle, picked: bool) {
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
