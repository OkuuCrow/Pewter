// Pewter's fonts. The files are built into the program
// so text looks right even before anything is installed.

use iced::Font;
use iced::font::{Family, Weight};
use pewter_theme::{Look, metrics};

/// Every font file, to be loaded when a window starts.
pub const FILES: [&[u8]; 5] = [
    include_bytes!("../../../data/fonts/Signika-SemiBold.ttf"),
    include_bytes!("../../../data/fonts/PTSansCaption-Regular.ttf"),
    include_bytes!("../../../data/fonts/PTSansCaption-Bold.ttf"),
    include_bytes!("../../../data/fonts/PTMono-Regular.ttf"),
    include_bytes!("../../../data/fonts/Jersey15-Regular.ttf"),
];

/// A font together with the size it is used at.
#[derive(Clone, Copy)]
pub struct TextStyle {
    pub font: Font,
    pub size: f32,
}

fn named(name: &'static str, weight: Weight) -> Font {
    Font {
        family: Family::Name(name),
        weight,
        ..Font::DEFAULT
    }
}

fn pixel() -> TextStyle {
    TextStyle {
        font: named("Jersey 15", Weight::Normal),
        size: metrics::PIXEL_TEXT,
    }
}

/// For menus, titles, buttons, and headings.
pub fn heading(look: &Look) -> TextStyle {
    if look.shape.pixel_font {
        return pixel();
    }
    TextStyle {
        font: named("Signika", Weight::Semibold),
        size: metrics::HEADING_TEXT,
    }
}

/// For everything else.
pub fn body(look: &Look) -> TextStyle {
    if look.shape.pixel_font {
        return pixel();
    }
    TextStyle {
        font: named("PT Sans Caption", Weight::Normal),
        size: metrics::BODY_TEXT,
    }
}
