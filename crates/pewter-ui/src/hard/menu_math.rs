// Where each row of a menu is, and which row the arrow keys go to next. A row
// written as "-" is a dividing line, which can never be picked. No drawing
// here, so it is easy to test.

use pewter_theme::metrics;

/// How tall a dividing line's row is.
const DIVIDER: f32 = 7.0;
/// Space above the first row and below the last.
pub const EDGE: f32 = 3.0;

pub fn is_divider(item: &str) -> bool {
    item == "-"
}

/// The top and height of row `index`, measured from the top of the menu.
pub fn row(items: &[String], index: usize) -> (f32, f32) {
    let height = |item: &String| {
        if is_divider(item) {
            DIVIDER
        } else {
            metrics::MENU_ITEM_HEIGHT
        }
    };
    let top: f32 = items.iter().take(index).map(height).sum();
    (EDGE + top, items.get(index).map_or(0.0, height))
}

/// How tall the whole menu is.
pub fn height(items: &[String]) -> f32 {
    row(items, items.len()).0 + EDGE
}

/// The row at `y`, unless it is a dividing line.
pub fn row_at(items: &[String], y: f32) -> Option<usize> {
    let index = (0..items.len()).find(|index| {
        let (top, height) = row(items, *index);
        y >= top && y < top + height
    })?;
    let item = items.get(index)?;
    (!is_divider(item)).then_some(index)
}

/// The next row that can be picked, going down or up from `from`. It stops at
/// the ends and does not wrap around.
pub fn step(items: &[String], from: Option<usize>, down: bool) -> Option<usize> {
    let pickable = |index: &usize| items.get(*index).is_some_and(|item| !is_divider(item));
    let found = match (from, down) {
        (None, true) => (0..items.len()).find(pickable),
        (None, false) => (0..items.len()).rev().find(pickable),
        (Some(at), true) => (at + 1..items.len()).find(pickable),
        (Some(at), false) => (0..at).rev().find(pickable),
    };
    found.or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<String> {
        ["Open", "-", "Close"].map(String::from).to_vec()
    }

    #[test]
    fn the_arrows_skip_dividing_lines_and_stop_at_the_ends() {
        assert_eq!(step(&items(), None, true), Some(0));
        assert_eq!(step(&items(), Some(0), true), Some(2));
        assert_eq!(step(&items(), Some(2), true), Some(2));
        assert_eq!(step(&items(), Some(2), false), Some(0));
    }

    #[test]
    fn a_dividing_line_cannot_be_pointed_at() {
        let (top, _) = row(&items(), 1);
        assert_eq!(row_at(&items(), top + 1.0), None);
        assert_eq!(row_at(&items(), row(&items(), 2).0), Some(2));
    }
}
