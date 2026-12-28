// Which way the interface reads. Languages such as Arabic and Hebrew read
// right to left, and then the whole layout is a mirror image: check marks sit
// on the right of their words, sliders fill from the right, and so on.
//
// It is one setting for the whole program, because it follows the person's
// language and not any one window. Set it before the first window is drawn.
//
// Controls keep their order in the code, so the Tab key still visits them in
// reading order. Only where they are drawn is flipped.

use std::sync::atomic::{AtomicBool, Ordering};

use iced::{Point, Rectangle};

static RIGHT_TO_LEFT: AtomicBool = AtomicBool::new(false);

pub fn set_right_to_left(on: bool) {
    RIGHT_TO_LEFT.store(on, Ordering::Relaxed);
}

pub fn right_to_left() -> bool {
    RIGHT_TO_LEFT.load(Ordering::Relaxed)
}

/// `part` as it should be drawn inside `whole`: unchanged when reading left to
/// right, and mirrored from one side to the other when reading right to left.
pub fn flip(part: Rectangle, whole: Rectangle) -> Rectangle {
    if !right_to_left() {
        return part;
    }
    Rectangle {
        x: whole.x + whole.width - (part.x - whole.x) - part.width,
        ..part
    }
}

/// Like `flip`, for only the left edge of something `width` wide, placed
/// `left` from the start of something `whole` wide.
pub fn start(left: f32, width: f32, whole: f32) -> f32 {
    if right_to_left() {
        whole - left - width
    } else {
        left
    }
}

/// A position across, mirrored within `whole` when reading right to left.
pub fn x(across: f32, whole: Rectangle) -> f32 {
    if right_to_left() {
        whole.x + whole.x + whole.width - across
    } else {
        across
    }
}

pub fn point(at: Point, whole: Rectangle) -> Point {
    Point::new(x(at.x, whole), at.y)
}
