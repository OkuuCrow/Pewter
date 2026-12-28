// How clickable controls are arranged and drawn. Sizes come from
// pewter-theme's metrics and colors from the current look. pressable.rs calls this.

use iced::advanced::layout;
use iced::widget::text;
use iced::{Element, Point, Rectangle, Renderer, Size};
use pewter_theme::{Look, metrics};

use super::Kind;
use crate::direction;
use crate::fonts;
use crate::hard::glyph_draw;
use crate::hard::paint;

#[path = "pressable_marks.rs"]
mod marks;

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

/// Controls drawn as a small mark with words beside it.
fn has_mark(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Checkbox(_) | Kind::Radio(_) | Kind::Disclosure(_)
    )
}

/// The control's name as a text element, grayed out if disabled.
pub fn words<'a, Message: 'a>(
    look: &Look,
    kind: Kind,
    name: &str,
    enabled: bool,
) -> Element<'a, Message> {
    let style = if has_mark(kind) {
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
    // An icon button's name is only for screen readers.
    let shown = if matches!(kind, Kind::Icon(_)) {
        ""
    } else {
        name
    };
    text(shown.to_string())
        .font(style.font)
        .size(style.size)
        .color(paint::color(color))
        .into()
}

/// Works out the control's size and where the words go inside it.
pub fn arrange(kind: Kind, words: layout::Node) -> layout::Node {
    let text_size = words.size();
    if has_mark(kind) {
        let height = text_size.height.max(metrics::CHECKBOX);
        let left = metrics::CHECKBOX + MARK_GAP;
        let size = Size::new(left + text_size.width, height);
        let left = direction::start(left, text_size.width, size.width);
        let spot = Point::new(left, (height - text_size.height) / 2.0);
        return layout::Node::with_children(size, vec![words.move_to(spot)]);
    }
    if matches!(kind, Kind::Icon(_)) {
        let size = Size::new(metrics::BUTTON_HEIGHT, metrics::BUTTON_HEIGHT);
        return layout::Node::with_children(size, vec![words]);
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
        Kind::Checkbox(check) => marks::checkbox(renderer, look, shown, area, check),
        Kind::Radio(picked) => marks::radio(renderer, look, shown, area, picked),
        Kind::Disclosure(open) => marks::triangle(renderer, look, shown, area, open),
        Kind::Tab(chosen) => tab(renderer, look, shown, area, chosen),
        Kind::Icon(rows) => {
            button_face(renderer, look, shown, area);
            let ink = if shown.enabled {
                look.colors.ink
            } else {
                look.disabled_ink()
            };
            glyph_draw::draw(renderer, rows, area, paint::color(ink));
        }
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

/// A tab is rounded on top only. The chosen one has the page's color; the
/// others are darker, so they look further back.
fn tab(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle, chosen: bool) {
    let colors = look.colors;
    let face = if chosen || shown.hover {
        colors.face
    } else {
        colors.face2
    };
    let edge = paint::color(if shown.focused {
        colors.accent
    } else {
        colors.edge
    });
    let corners = iced::border::Radius {
        top_left: 7.0,
        top_right: 7.0,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };
    paint::shaped(renderer, area, corners, paint::color(face), Some(edge));
    let inside = paint::shrink(area, 1.0);
    let (hi, lo) = (paint::color(colors.hi), paint::color(colors.lo));
    paint::bevel(renderer, inside, 4.0, hi, lo);
    if chosen {
        // Paint over the outline and shadow along the bottom, so the chosen
        // tab opens into the page under it.
        let opening = Rectangle {
            x: area.x + 1.0,
            // Three rows, because the tab may not sit on a whole pixel.
            y: area.y + area.height - 3.0,
            width: area.width - 2.0,
            height: 3.0,
        };
        paint::fill(renderer, opening, paint::color(face));
    }
    if shown.focused {
        let ring = paint::shrink(area, 3.0);
        paint::bevel(renderer, ring, 0.0, edge, edge);
    }
}
