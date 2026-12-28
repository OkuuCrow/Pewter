// The little note that appears beside the mouse. hover.rs decides when.

use iced::advanced::{Layout, layout, mouse, overlay, renderer};
use iced::{Point, Rectangle, Renderer, Size, Theme};
use pewter_theme::{Look, metrics};

use super::menu_list::words as draw_words;
use super::paint;
use crate::direction::{self, right_to_left};

/// Room to give each letter. Text cannot be measured from here, so this is
/// generous rather than exact.
const LETTER: f32 = 7.5;

pub struct Bubble<'a> {
    pub look: &'a Look,
    pub words: &'a str,
    /// Where the mouse was when the note appeared.
    pub at: Point,
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for Bubble<'_> {
    fn layout(&mut self, _: &Renderer, screen: Size) -> layout::Node {
        let width = self.words.chars().count() as f32 * LETTER + 12.0;
        let height = metrics::MENU_ITEM_HEIGHT;
        let start = if right_to_left() {
            self.at.x - width
        } else {
            self.at.x
        };
        let x = start.min(screen.width - width).max(0.0);
        // Below the pointer, or above it at the bottom of the screen.
        let mut y = self.at.y + 20.0;
        if y + height > screen.height {
            y = self.at.y - height - 4.0;
        }
        layout::Node::new(Size::new(width, height)).move_to(Point::new(x.round(), y.round()))
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let area: Rectangle = layout.bounds();
        let colors = self.look.colors;
        let edge = paint::color(colors.edge);
        paint::rounded(renderer, area, 0.0, paint::color(colors.paper), Some(edge));
        let at = Point::new(area.x + 6.0, area.center_y());
        let at = direction::point(at, area);
        draw_words(
            renderer,
            self.look,
            self.words,
            at,
            paint::color(colors.ink),
        );
    }
}
