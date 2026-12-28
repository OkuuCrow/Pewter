// The things that can go wrong while reading a look file.
// look.rs and color.rs return these, and apps show the message to the user.

use std::fmt;

/// Why a look could not be loaded.
#[derive(Debug)]
pub enum ThemeError {
    /// A color was not written as #RRGGBB.
    BadColor(String),
    /// The file is not valid TOML, or a setting is missing. Says which line.
    BadFile(String),
    /// The file was written by a newer Pewter than this one.
    TooNew(u32),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThemeError::BadColor(text) => {
                write!(out, "\"{text}\" is not a color. Write it like #2C766F.")
            }
            ThemeError::BadFile(reason) => write!(out, "This look file has a mistake. {reason}"),
            ThemeError::TooNew(version) => write!(
                out,
                "This look uses format {version}, which is newer than this Pewter. Update Pewter."
            ),
        }
    }
}

impl std::error::Error for ThemeError {}
