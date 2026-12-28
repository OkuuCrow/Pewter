// Draws the small pictures on icon buttons. A glyph is a list of rows, where
// '#' is a dot of ink, so it can be read and changed in any text editor and
// stays crisp.

use iced::{Point, Rectangle, Renderer, Size};

use super::paint;

/// Draws `rows` in the middle of `area`.
pub fn draw(renderer: &mut Renderer, rows: &[&str], area: Rectangle, ink: iced::Color) {
    let width = rows.first().map_or(0, |row| row.len()) as f32;
    let left = (area.center_x() - width / 2.0).round();
    let top = (area.center_y() - rows.len() as f32 / 2.0).round();
    for (down, row) in rows.iter().enumerate() {
        for (across, dot) in row.chars().enumerate() {
            if dot == '#' {
                let at = Point::new(left + across as f32, top + down as f32);
                paint::fill(renderer, Rectangle::new(at, Size::new(1.0, 1.0)), ink);
            }
        }
    }
}
