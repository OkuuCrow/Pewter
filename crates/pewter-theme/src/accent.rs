// The accent is the one color the user picks: selections, default buttons, and
// progress bars. This file works out the lighter and darker versions of it and
// which text color stays readable on top. look.rs puts the result into a look.

use crate::color::Color;

/// Section 6.1: text on an accent needs at least this much contrast.
pub const MINIMUM_CONTRAST: f32 = 4.5;

const LIGHTEN_AMOUNT: f32 = 0.5;
const DARKEN_AMOUNT: f32 = 0.36;
/// Pewter's near-black ink, softer on the eyes than pure black.
const DARK_TEXT: Color = Color::rgb(0x1C, 0x20, 0x23);

/// The accents offered in the Appearance panel.
pub const PRESETS: [(&str, Color); 7] = [
    ("Verdigris", Color::rgb(0x2C, 0x76, 0x6F)),
    ("Plum", Color::rgb(0x7A, 0x3B, 0x69)),
    ("Cobalt", Color::rgb(0x2F, 0x5F, 0xA3)),
    ("Brick", Color::rgb(0xA6, 0x47, 0x3B)),
    ("Moss", Color::rgb(0x5B, 0x7A, 0x34)),
    ("Marigold", Color::rgb(0xC9, 0x8A, 0x22)),
    ("Steel", Color::rgb(0x56, 0x63, 0x6B)),
];

/// An accent color together with the colors worked out from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accent {
    pub base: Color,
    pub light: Color,
    pub dark: Color,
    pub text: Color,
}

impl Accent {
    pub fn from_color(base: Color) -> Accent {
        Accent {
            base,
            light: base.mix(Color::WHITE, LIGHTEN_AMOUNT),
            dark: base.mix(Color::BLACK, DARKEN_AMOUNT),
            text: readable_text_on(base),
        }
    }
}

/// Picks a text color that can be read on `background`.
pub fn readable_text_on(background: Color) -> Color {
    for text in [Color::WHITE, DARK_TEXT] {
        if background.contrast_with(text) >= MINIMUM_CONTRAST {
            return text;
        }
    }
    // Some medium colors are too close to both. Pure black or pure white always
    // reaches 4.5 on whatever is left, and here only black can be left.
    Color::BLACK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_on_every_preset() {
        for (name, color) in PRESETS {
            let text = readable_text_on(color);
            assert!(color.contrast_with(text) >= MINIMUM_CONTRAST, "{name}");
        }
    }

    #[test]
    fn text_is_readable_on_any_custom_color() {
        // Stepping by 5 covers 140,000 colors, including the awkward middle ones.
        for red in (0..=255).step_by(5) {
            for green in (0..=255).step_by(5) {
                for blue in (0..=255).step_by(5) {
                    let color = Color::rgb(red, green, blue);
                    let ratio = color.contrast_with(readable_text_on(color));
                    assert!(ratio >= MINIMUM_CONTRAST, "{color:?} only reaches {ratio}");
                }
            }
        }
    }
}
