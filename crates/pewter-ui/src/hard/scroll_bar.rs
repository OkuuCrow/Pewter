// Where the parts of a scroll bar are and how they look. scroll.rs decides what
// pressing each part does.

use iced::{Point, Rectangle, Renderer};
use pewter_theme::{Look, metrics};

use super::paint;
use super::scroll_math::{Sizes, Thumb};
use crate::direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    UpArrow,
    DownArrow,
    /// The empty track above the thumb.
    PageUp,
    /// The empty track below the thumb.
    PageDown,
    Thumb,
}

/// The pieces of one bar.
#[derive(Debug, Clone, Copy)]
pub struct Bar {
    pub area: Rectangle,
}

impl Bar {
    /// The bar along the right side of a scroll view.
    pub fn beside(view: Rectangle) -> Bar {
        let right = Rectangle {
            x: view.x + view.width - metrics::SCROLL_BAR,
            width: metrics::SCROLL_BAR,
            ..view
        };
        // Reading right to left, the bar is on the left.
        Bar {
            area: direction::flip(right, view),
        }
    }

    pub fn track(&self) -> Rectangle {
        Rectangle {
            y: self.area.y + metrics::SCROLL_BAR,
            height: (self.area.height - metrics::SCROLL_BAR * 2.0).max(0.0),
            ..self.area
        }
    }

    fn arrow(&self, at_bottom: bool) -> Rectangle {
        let lower = self.area.height - metrics::SCROLL_BAR;
        Rectangle {
            y: self.area.y + if at_bottom { lower } else { 0.0 },
            height: metrics::SCROLL_BAR,
            ..self.area
        }
    }

    fn thumb_area(&self, thumb: Thumb) -> Rectangle {
        Rectangle {
            y: self.track().y + thumb.top,
            height: thumb.height,
            ..self.area
        }
    }

    /// What is under `point`, if it is on the bar.
    pub fn part_at(&self, point: Point, sizes: Sizes, offset: f32) -> Option<Part> {
        if !self.area.contains(point) {
            return None;
        }
        if self.arrow(false).contains(point) {
            return Some(Part::UpArrow);
        }
        if self.arrow(true).contains(point) {
            return Some(Part::DownArrow);
        }
        let thumb = self.thumb_area(sizes.thumb(offset)?);
        Some(if point.y < thumb.y {
            Part::PageUp
        } else if point.y >= thumb.y + thumb.height {
            Part::PageDown
        } else {
            Part::Thumb
        })
    }

    pub fn draw(
        &self,
        renderer: &mut Renderer,
        look: &Look,
        thumb: Option<Thumb>,
        focused: bool,
        pointer: Option<Point>,
        held: Option<Part>,
    ) {
        let colors = look.colors;
        let edge = paint::color(if focused { colors.accent } else { colors.edge });
        let face2 = paint::color(colors.face2);
        paint::rounded(renderer, self.area, 0.0, face2, Some(edge));
        for at_bottom in [false, true] {
            let button = self.arrow(at_bottom);
            let part = if at_bottom {
                Part::DownArrow
            } else {
                Part::UpArrow
            };
            let over = pointer.is_some_and(|point| button.contains(point));
            let face = paint::raised_face(look, over, held == Some(part));
            raised(renderer, look, edge, face, button);
            triangle(renderer, look, button, !at_bottom, thumb.is_some());
        }
        if let Some(thumb) = thumb {
            let area = self.thumb_area(thumb);
            let over = pointer.is_some_and(|point| area.contains(point));
            let face = paint::raised_face(look, over, held == Some(Part::Thumb));
            raised(renderer, look, edge, face, area);
        }
    }
}

fn raised(
    renderer: &mut Renderer,
    look: &Look,
    edge: iced::Color,
    face: iced::Color,
    area: Rectangle,
) {
    let colors = look.colors;
    paint::rounded(renderer, area, 0.0, face, Some(edge));
    let (hi, lo) = (paint::color(colors.hi), paint::color(colors.lo));
    paint::bevel(renderer, paint::shrink(area, 1.0), 0.0, hi, lo);
}

/// A small triangle made of four rows, so it stays crisp.
fn triangle(renderer: &mut Renderer, look: &Look, area: Rectangle, up: bool, enabled: bool) {
    let ink = paint::color(if enabled {
        look.colors.ink
    } else {
        look.disabled_ink()
    });
    for row in 0..4u8 {
        let width = f32::from(if up { row } else { 3 - row }) * 2.0 + 1.0;
        let line = Rectangle {
            x: (area.center_x() - width / 2.0).floor(),
            y: (area.center_y() - 2.0).floor() + f32::from(row),
            width,
            height: 1.0,
        };
        paint::fill(renderer, line, ink);
    }
}
