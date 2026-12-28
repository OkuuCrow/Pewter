// The controls built on the grid: icon grids, color pickers, and date pickers.

use iced::Element;
use iced::widget::{Column, Row};
use pewter_theme::{Color, Look};

use crate::controls::{icon_button, label, reading_order};
use crate::direction::right_to_left;
use crate::glyphs;
use crate::hard::date_math::Month;
use crate::hard::grid::{Cell, Choice, Grid};

const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

fn icon_cells(icons: &[(&'static [&'static str], &str)]) -> Vec<Cell> {
    let cell = |(glyph, name): &(&'static [&'static str], &str)| Cell::Icon {
        glyph,
        name: name.to_string(),
    };
    icons.iter().map(cell).collect()
}

/// Pictures with names, `columns` to a row. `on_pick` is sent the number of
/// the one picked.
pub fn icon_grid<'a, Message: 'a>(
    look: &Look,
    name: &str,
    icons: &[(&'static [&'static str], &str)],
    columns: usize,
    picked: Option<usize>,
    on_pick: fn(usize) -> Message,
) -> Element<'a, Message> {
    let choice = Choice::One { picked, on_pick };
    Grid::new(look, name, icon_cells(icons), columns, choice).into()
}

/// An icon grid where several can be picked: drag a box around them, then
/// drag them together. Dropping is up to whoever owns the icons.
pub fn icon_field<'a, Message: 'a>(
    look: &Look,
    name: &str,
    icons: &[(&'static [&'static str], &str)],
    columns: usize,
    picked: &[usize],
    on_pick: fn(Vec<usize>) -> Message,
) -> Element<'a, Message> {
    let choice = Choice::Many {
        picked: picked.to_vec(),
        on_pick,
    };
    Grid::new(look, name, icon_cells(icons), columns, choice).into()
}

/// Patches of color to choose from, each with a name for screen readers.
pub fn color_picker<'a, Message: 'a>(
    look: &Look,
    name: &str,
    colors: &[(&str, Color)],
    picked: usize,
    on_pick: fn(usize) -> Message,
) -> Element<'a, Message> {
    let cells = colors
        .iter()
        .map(|(name, color)| Cell::Swatch {
            color: *color,
            name: name.to_string(),
        })
        .collect();
    let choice = Choice::One {
        picked: Some(picked),
        on_pick,
    };
    Grid::new(look, name, cells, 8, choice).into()
}

/// A month of days, with arrows to reach other months. `picked` is a day of the
/// shown month. `on_pick` is sent the square that was picked; turn it into a
/// day with `day_of`.
pub fn date_picker<'a, Message: Clone + 'a>(
    look: &Look,
    month: Month,
    picked: Option<u8>,
    on_month: fn(Month) -> Message,
    on_pick: fn(usize) -> Message,
) -> Element<'a, Message> {
    let mut cells: Vec<Cell> = WEEKDAYS.iter().map(|day| Cell::Heading(day)).collect();
    let before = 7 + usize::from(month.first_weekday());
    cells.resize(before, Cell::Blank);
    cells.extend((1..=month.days()).map(Cell::Day));
    // Always six weeks, so the picker does not change height between months.
    cells.resize(49, Cell::Blank);
    let square = picked.map(|day| before + usize::from(day.saturating_sub(1)));
    // "Earlier" points back the way the words come from.
    let (back, forward) = if right_to_left() {
        (glyphs::FORWARD, glyphs::BACK)
    } else {
        (glyphs::BACK, glyphs::FORWARD)
    };
    let header = Row::new()
        .push(icon_button(look, "Earlier month", back).on_press(on_month(month.previous())))
        .push(icon_button(look, "Later month", forward).on_press(on_month(month.next())))
        .push(label(look, &month.name()))
        .spacing(6)
        .align_y(iced::Center);
    let header = reading_order(header.into());
    let side = if right_to_left() {
        iced::Right
    } else {
        iced::Left
    };
    Column::new()
        .push(header)
        .push(Grid::new(
            look,
            "Days",
            cells,
            7,
            Choice::One {
                picked: square,
                on_pick,
            },
        ))
        .spacing(6)
        .align_x(side)
        .into()
}

/// The day of the month in a square of the date picker.
pub fn day_of(month: Month, square: usize) -> Option<u8> {
    let day = square.checked_sub(7 + usize::from(month.first_weekday()))? + 1;
    u8::try_from(day).ok().filter(|day| *day <= month.days())
}
