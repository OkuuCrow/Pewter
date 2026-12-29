// How sliders and steppers look. range.rs calls this.

use iced::{Point, Rectangle, Renderer, Size};
use pewter_theme::{Look, metrics};

use super::Style;
use crate::direction;
use crate::hard::paint;

const SLIDER_WIDTH: f32 = 180.0;
const TRACK_HEIGHT: f32 = 7.0;
const KNOB_WIDTH: f32 = 11.0;
const KNOB_HEIGHT: f32 = 18.0;
const TICK_HEIGHT: f32 = 4.0;
const STEPPER_WIDTH: f32 = 15.0;

/// What to draw.
#[derive(Debug, Clone, Copy)]
pub struct Shown {
    /// Where the knob is, from 0.0 to 1.0.
    pub fraction: f32,
    /// How many steps to mark under the track. Zero draws no marks.
    pub ticks: u32,
    pub focused: bool,
    pub enabled: bool,
    /// Where the mouse is, and whether its button is held on this control.
    pub pointer: Option<Point>,
    pub held: bool,
}

pub fn size(style: Style) -> Size {
    match style {
        Style::Stepper => Size::new(STEPPER_WIDTH, metrics::FIELD_HEIGHT),
        Style::Slider => Size::new(SLIDER_WIDTH, metrics::FIELD_HEIGHT),
        Style::SliderWithTicks => {
            Size::new(SLIDER_WIDTH, metrics::FIELD_HEIGHT + TICK_HEIGHT + 2.0)
        }
    }
}

fn outline(look: &Look, shown: Shown) -> iced::Color {
    paint::color(if !shown.enabled {
        look.disabled_ink()
    } else if shown.focused {
        look.colors.accent
    } else {
        look.colors.edge
    })
}

pub fn slider(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle) {
    let colors = look.colors;
    let middle = area.y + metrics::FIELD_HEIGHT / 2.0;
    let track = Rectangle {
        y: (middle - TRACK_HEIGHT / 2.0).round(),
        height: TRACK_HEIGHT,
        ..area
    };
    let edge = outline(look, shown);
    paint::rounded(renderer, track, 3.0, paint::color(colors.face2), Some(edge));

    let travel = area.width - KNOB_WIDTH;
    let knob_left = (area.x + travel * shown.fraction).round();
    let filled = Rectangle {
        width: knob_left - area.x + KNOB_WIDTH / 2.0,
        ..track
    };
    // Everything is worked out left to right, then flipped if need be.
    let filled = direction::flip(filled, track);
    let accent = if shown.enabled {
        colors.accent
    } else {
        look.disabled_ink()
    };
    paint::rounded(renderer, filled, 3.0, paint::color(accent), Some(edge));

    ticks(renderer, look, shown, area);

    let knob = Rectangle {
        x: knob_left,
        y: (middle - KNOB_HEIGHT / 2.0).round(),
        width: KNOB_WIDTH,
        height: KNOB_HEIGHT,
    };
    raised(renderer, look, shown, direction::flip(knob, area));
}

fn ticks(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle) {
    if shown.ticks == 0 {
        return;
    }
    let travel = area.width - KNOB_WIDTH;
    for step in 0..=shown.ticks {
        let offset = travel * step as f32 / shown.ticks as f32;
        let tick = Rectangle {
            x: (area.x + KNOB_WIDTH / 2.0 + offset).floor(),
            y: area.y + metrics::FIELD_HEIGHT,
            width: 1.0,
            height: TICK_HEIGHT,
        };
        paint::fill(renderer, tick, paint::color(look.colors.dim));
    }
}

/// A raised gray piece: the slider's knob or one half of a stepper.
fn raised(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle) {
    let colors = look.colors;
    let edge = outline(look, shown);
    let over = shown.enabled && shown.pointer.is_some_and(|point| area.contains(point));
    // A slider's knob stays pressed while dragged, wherever the mouse is.
    let pressed = shown.held && (over || area.width < KNOB_WIDTH + 1.0);
    let face = paint::raised_face(look, over, pressed);
    paint::rounded(renderer, area, 3.0, face, Some(edge));
    let (hi, lo) = (paint::color(colors.hi), paint::color(colors.lo));
    paint::bevel(renderer, paint::shrink(area, 1.0), 1.0, hi, lo);
}

pub fn stepper(renderer: &mut Renderer, look: &Look, shown: Shown, area: Rectangle) {
    // On whole pixels: a smoothed edge between them would come out a shade
    // differently each time part of it was repainted.
    let area = Rectangle {
        y: area.y.round(),
        ..area
    };
    let half = area.height / 2.0;
    let ink = paint::color(if shown.enabled {
        look.colors.ink
    } else {
        look.disabled_ink()
    });
    // One outline round both arrows, and a flat face for each. Two separate
    // rounded boxes would touch, and their smoothed edges would bleed.
    let edge = outline(look, shown);
    let face = paint::color(look.colors.face);
    paint::rounded(renderer, area, 3.0, face, Some(edge));
    let middle = Rectangle {
        y: area.y + half,
        height: 1.0,
        ..paint::shrink(area, 1.0)
    };
    paint::fill(
        renderer,
        Rectangle {
            x: area.x + 1.0,
            ..middle
        },
        edge,
    );
    for (top, points_up) in [(area.y, true), (area.y + half, false)] {
        let piece = Rectangle {
            y: top,
            height: half,
            ..area
        };
        let over = shown.enabled && shown.pointer.is_some_and(|point| piece.contains(point));
        let shade = paint::raised_face(look, over, over && shown.held);
        let inside = paint::shrink(piece, 1.0);
        paint::fill(renderer, inside, shade);
        let (hi, lo) = (paint::color(look.colors.hi), paint::color(look.colors.lo));
        paint::bevel(renderer, inside, 0.0, hi, lo);
        // A small triangle made of three rows, so it stays crisp.
        for row in 0..3u8 {
            let width = if points_up { row } else { 2 - row };
            let width = f32::from(width) * 2.0 + 1.0;
            let line = Rectangle {
                x: (piece.center_x() - width / 2.0).floor(),
                y: (piece.center_y() - 1.5).floor() + f32::from(row),
                width,
                height: 1.0,
            };
            paint::fill(renderer, line, ink);
        }
    }
}
