// One color, plus the small bits of color math Pewter needs: reading "#RRGGBB",
// mixing two colors, and measuring contrast (how easy text is to read on a
// background). accent.rs and look.rs build on this.

use serde::Deserialize;

use crate::error::ThemeError;

/// A solid color. Pewter never uses see-through colors for panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Color {
    pub const BLACK: Color = Color::rgb(0x00, 0x00, 0x00);
    pub const WHITE: Color = Color::rgb(0xFF, 0xFF, 0xFF);

    pub const fn rgb(red: u8, green: u8, blue: u8) -> Color {
        Color { red, green, blue }
    }

    /// Reads a color written as "#RRGGBB".
    pub fn from_hex(text: &str) -> Result<Color, ThemeError> {
        let bad = || ThemeError::BadColor(text.to_string());
        let digits = text.strip_prefix('#').ok_or_else(bad)?;
        // Checking for ASCII hex first also rules out a "+" sign, which the
        // number reader below would otherwise accept.
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(bad());
        }
        let number = u32::from_str_radix(digits, 16).map_err(|_| bad())?;
        let [_, red, green, blue] = number.to_be_bytes();
        Ok(Color::rgb(red, green, blue))
    }

    /// Blends toward `other`. An amount of 0.0 keeps this color, 1.0 gives `other`.
    pub fn mix(self, other: Color, amount: f32) -> Color {
        let amount = amount.clamp(0.0, 1.0);
        let blend = |from: u8, to: u8| {
            let mixed = f32::from(from) + (f32::from(to) - f32::from(from)) * amount;
            mixed.round() as u8
        };
        Color::rgb(
            blend(self.red, other.red),
            blend(self.green, other.green),
            blend(self.blue, other.blue),
        )
    }

    /// How bright the color looks to a person, from 0.0 (black) to 1.0 (white).
    /// This is the "relative luminance" formula from the WCAG 2 web standard.
    fn luminance(self) -> f32 {
        let linear = |channel: u8| {
            let value = f32::from(channel) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.red) + 0.7152 * linear(self.green) + 0.0722 * linear(self.blue)
    }

    /// The WCAG contrast ratio between two colors, from 1.0 (same) to 21.0.
    pub fn contrast_with(self, other: Color) -> f32 {
        let first = self.luminance() + 0.05;
        let second = other.luminance() + 0.05;
        first.max(second) / first.min(second)
    }
}

impl TryFrom<String> for Color {
    type Error = ThemeError;

    fn try_from(text: String) -> Result<Color, ThemeError> {
        Color::from_hex(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_hex_colors() {
        assert_eq!(
            Color::from_hex("#2C766F").unwrap(),
            Color::rgb(0x2C, 0x76, 0x6F)
        );
    }

    #[test]
    fn rejects_things_that_are_not_colors() {
        for text in ["2C766F", "#2C766", "#+12345", "#GGGGGG", "#ééé", ""] {
            assert!(Color::from_hex(text).is_err(), "{text} should be rejected");
        }
    }

    #[test]
    fn black_on_white_has_the_highest_contrast() {
        let ratio = Color::BLACK.contrast_with(Color::WHITE);
        assert!((ratio - 21.0).abs() < 0.01);
    }
}
