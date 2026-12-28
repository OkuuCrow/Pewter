// A "look" is one TOML file holding every color and shape choice (section 6.1
// of the design). This file reads them. The four built-in looks are compiled into
// the program so Pewter can always draw, even if data files are missing.

use serde::Deserialize;

use crate::accent::Accent;
use crate::color::Color;
use crate::error::ThemeError;

/// The newest look file format this code understands.
const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize)]
pub struct Look {
    pub version: u32,
    pub name: String,
    pub shape: Shape,
    pub colors: Colors,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Shape {
    pub window_corner: u16,
    pub shadow_right: u16,
    pub shadow_down: u16,
    pub pixel_font: bool,
}

/// The color tokens. The names match design/tokens.toml.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Colors {
    pub face: Color,
    pub face2: Color,
    pub hi: Color,
    pub lo: Color,
    pub mid: Color,
    pub edge: Color,
    pub ink: Color,
    pub dim: Color,
    pub paper: Color,
    pub accent: Color,
    pub accent_light: Color,
    pub accent_dark: Color,
    pub accent_text: Color,
    pub backdrop_color: Color,
    pub ridge_light: Color,
    pub ridge_dark: Color,
    pub link: Color,
}

/// How far disabled ink sits from the gray behind it toward the dim text color.
const DISABLED_STRENGTH: f32 = 0.65;

impl Look {
    /// The color for a thin frame drawn on the gray face. Usually the soft
    /// shadow color, but a flat look has none that shows, so it uses the edge.
    pub fn frame_ink(&self) -> Color {
        if self.colors.lo.contrast_with(self.colors.face) < 1.2 {
            self.colors.edge
        } else {
            self.colors.lo
        }
    }

    /// The color for the words and outlines of a disabled control. It is faded,
    /// but must stay visible in every look.
    pub fn disabled_ink(&self) -> Color {
        self.colors.face.mix(self.colors.dim, DISABLED_STRENGTH)
    }

    /// Reads a look from the text of a look file.
    pub fn from_toml(text: &str) -> Result<Look, ThemeError> {
        let look: Look =
            toml::from_str(text).map_err(|error| ThemeError::BadFile(error.to_string()))?;
        if look.version > CURRENT_VERSION {
            return Err(ThemeError::TooNew(look.version));
        }
        Ok(look)
    }

    /// Returns a copy of this look using a different accent color.
    pub fn with_accent(&self, accent: Accent) -> Look {
        let mut look = self.clone();
        look.colors.accent = accent.base;
        look.colors.accent_light = accent.light;
        look.colors.accent_dark = accent.dark;
        look.colors.accent_text = accent.text;
        look
    }
}

/// The four looks that ship with Pewter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltInLook {
    Pewter,
    Polished,
    Slate,
    Midnight,
}

impl BuiltInLook {
    pub const ALL: [BuiltInLook; 4] = [
        BuiltInLook::Pewter,
        BuiltInLook::Polished,
        BuiltInLook::Slate,
        BuiltInLook::Midnight,
    ];

    fn file_text(self) -> &'static str {
        match self {
            BuiltInLook::Pewter => include_str!("../../../data/looks/pewter.toml"),
            BuiltInLook::Polished => include_str!("../../../data/looks/polished.toml"),
            BuiltInLook::Slate => include_str!("../../../data/looks/slate.toml"),
            BuiltInLook::Midnight => include_str!("../../../data/looks/midnight.toml"),
        }
    }

    pub fn load(self) -> Result<Look, ThemeError> {
        Look::from_toml(self.file_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_look_loads() {
        for built_in in BuiltInLook::ALL {
            built_in.load().unwrap();
        }
    }

    #[test]
    fn colors_match_the_design_table() {
        let look = BuiltInLook::Midnight.load().unwrap();
        assert_eq!(look.colors.face, Color::from_hex("#343B42").unwrap());
        assert_eq!(look.colors.accent, Color::from_hex("#E0A13A").unwrap());
        assert_eq!(look.colors.accent_text, Color::from_hex("#1A1408").unwrap());
    }

    #[test]
    fn disabled_controls_can_be_seen_but_look_faded() {
        for built_in in BuiltInLook::ALL {
            let look = built_in.load().unwrap();
            let faded = look.disabled_ink().contrast_with(look.colors.face);
            let normal = look.colors.ink.contrast_with(look.colors.face);
            assert!(faded >= 2.0, "{}: {faded}", look.name);
            assert!(faded < normal * 0.6, "{}: not faded enough", look.name);
        }
    }

    #[test]
    fn frames_can_be_seen_in_every_look() {
        for built_in in BuiltInLook::ALL {
            let look = built_in.load().unwrap();
            let contrast = look.frame_ink().contrast_with(look.colors.face);
            assert!(contrast >= 1.2, "{}: {contrast}", look.name);
        }
    }

    #[test]
    fn a_broken_file_says_which_line_is_wrong() {
        let error = Look::from_toml("version = 1\nname = ").unwrap_err();
        assert!(error.to_string().contains("line 2"), "{error}");
    }

    #[test]
    fn a_newer_file_is_refused() {
        let text = BuiltInLook::Pewter
            .file_text()
            .replace("version = 1", "version = 99");
        assert!(matches!(
            Look::from_toml(&text),
            Err(ThemeError::TooNew(99))
        ));
    }

    #[test]
    fn changing_the_accent_leaves_the_rest_alone() {
        let look = BuiltInLook::Pewter.load().unwrap();
        let plum = Accent::from_color(Color::rgb(0x7A, 0x3B, 0x69));
        let changed = look.with_accent(plum);
        assert_eq!(changed.colors.accent, plum.base);
        assert_eq!(changed.colors.face, look.colors.face);
    }
}
