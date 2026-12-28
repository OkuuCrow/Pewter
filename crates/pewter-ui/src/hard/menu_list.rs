// An open menu: the box of rows that floats over the window. menu_button.rs and
// context_menu.rs own one each, and decide what opens it.
//
// The toolkit draws pop-ups in a separate layer called an "overlay". The mouse
// is handled there. That layer cannot speak to screen readers, so the control
// that owns the menu handles the keyboard and describes the rows itself.

use iced::advanced::text::Renderer as _;
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer, text};
use iced::{Event, Point, Rectangle, Renderer, Size, Theme, alignment};
use pewter_theme::{Look, metrics};

use super::menu_math::{self as math, is_divider};
use super::paint;
use crate::direction::{self, right_to_left};
use crate::fonts;

pub const WIDTH: f32 = 180.0;

/// What is remembered about a menu between redraws.
#[derive(Debug, Default)]
pub struct MenuState {
    /// Where the menu hangs from, while it is open.
    pub anchor: Option<Rectangle>,
    /// The row under the mouse or picked out with the arrow keys.
    pub lit: Option<usize>,
    /// Where it was drawn last.
    pub area: Rectangle,
}

impl MenuState {
    pub fn open(&mut self, anchor: Rectangle, lit: Option<usize>) {
        self.anchor = Some(anchor);
        self.lit = lit;
        self.area = place(anchor, 0.0, Size::INFINITE);
    }

    pub fn close(&mut self) {
        self.anchor = None;
        self.lit = None;
    }
}

/// Below the anchor if there is room, otherwise above, and always on screen.
fn place(anchor: Rectangle, height: f32, screen: Size) -> Rectangle {
    let below = anchor.y + anchor.height;
    let y = if below + height > screen.height {
        (anchor.y - height).max(0.0)
    } else {
        below
    };
    // A menu lines up with the side of its button that reading starts from.
    let start = if right_to_left() {
        anchor.x + anchor.width - WIDTH
    } else {
        anchor.x
    };
    let x = start.min(screen.width - WIDTH).max(0.0);
    Rectangle::new(Point::new(x, y), Size::new(WIDTH, height))
}

pub struct MenuList<'a, Message> {
    pub look: &'a Look,
    pub items: &'a [String],
    /// The row with a check mark beside it.
    pub checked: Option<usize>,
    pub state: &'a mut MenuState,
    pub on_pick: fn(usize) -> Message,
}

impl<Message> MenuList<'_, Message> {
    fn row_under(&self, cursor: mouse::Cursor) -> Option<usize> {
        let point = cursor.position()?;
        let area = self.state.area;
        area.contains(point)
            .then(|| math::row_at(self.items, point.y - area.y))?
    }

    fn draw_row(&self, renderer: &mut Renderer, index: usize, item: &str) {
        let colors = self.look.colors;
        let area = self.state.area;
        let (top, height) = math::row(self.items, index);
        let row = Rectangle {
            x: area.x + 1.0,
            y: area.y + top,
            width: area.width - 2.0,
            height,
        };
        if is_divider(item) {
            let line = Rectangle {
                y: (row.y + height / 2.0).floor(),
                height: 1.0,
                ..row
            };
            paint::fill(renderer, line, paint::color(self.look.frame_ink()));
            return;
        }
        let lit = self.state.lit == Some(index);
        if lit {
            paint::fill(renderer, row, paint::color(colors.accent));
        }
        let ink = paint::color(if lit { colors.accent_text } else { colors.ink });
        let left = row.x + metrics::MENU_CHECK_COLUMN + 6.0;
        words(
            renderer,
            self.look,
            item,
            direction::point(Point::new(left, row.center_y()), row),
            ink,
        );
        if self.checked == Some(index) {
            let dot = Rectangle::new(
                Point::new(row.x + 6.0, (row.center_y() - 3.0).round()),
                Size::new(6.0, 6.0),
            );
            paint::rounded(renderer, direction::flip(dot, row), 3.0, ink, None);
        }
    }
}

/// One line of words, its left side and middle at `at`.
pub fn words(renderer: &mut Renderer, look: &Look, words: &str, at: Point, ink: iced::Color) {
    words_in(renderer, look, words, at, ink, WIDTH * 2.0);
}

/// Like `words`, cut off after `width`.
pub fn words_in(
    renderer: &mut Renderer,
    look: &Look,
    words: &str,
    at: Point,
    ink: iced::Color,
    width: f32,
) {
    let style = fonts::heading(look);
    let line = text::Text {
        content: words.to_string(),
        // A real width, so the toolkit knows which pixels to repaint.
        bounds: Size::new(width, metrics::MENU_ITEM_HEIGHT),
        size: style.size.into(),
        line_height: text::LineHeight::default(),
        font: style.font,
        // Reading right to left, `at` is where the words end.
        align_x: if right_to_left() {
            text::Alignment::Right
        } else {
            text::Alignment::Default
        },
        align_y: alignment::Vertical::Center,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
        ellipsize: text::Ellipsize::default(),
    };
    let clip = Rectangle::new(
        Point::new(
            if right_to_left() { at.x - width } else { at.x },
            at.y - metrics::MENU_ITEM_HEIGHT / 2.0,
        ),
        Size::new(width.max(0.0), metrics::MENU_ITEM_HEIGHT),
    );
    renderer.fill_text(line, at, ink, clip);
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for MenuList<'_, Message> {
    fn layout(&mut self, _: &Renderer, screen: Size) -> layout::Node {
        if let Some(anchor) = self.state.anchor {
            self.state.area = place(anchor, math::height(self.items), screen);
        }
        let area = self.state.area;
        layout::Node::new(area.size()).move_to(area.position())
    }

    fn update(
        &mut self,
        event: &Event,
        _: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let Event::Mouse(event) = event else {
            return;
        };
        match event {
            mouse::Event::CursorMoved { .. } => {
                if let Some(row) = self.row_under(cursor) {
                    self.state.lit = Some(row);
                    shell.request_redraw();
                }
            }
            // Letting go over a row picks it, whether the menu was opened by
            // a click before or by this same press and drag.
            mouse::Event::ButtonReleased(_) => {
                if let Some(row) = self.row_under(cursor) {
                    shell.publish((self.on_pick)(row));
                    self.state.close();
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            mouse::Event::ButtonPressed(_) => {
                if !cursor.is_over(self.state.area) {
                    self.state.close();
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        _: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let colors = self.look.colors;
        let area = self.state.area;
        let edge = paint::color(colors.edge);
        let shadow = Rectangle {
            x: area.x + f32::from(self.look.shape.shadow_right),
            y: area.y + f32::from(self.look.shape.shadow_down),
            ..area
        };
        paint::fill(renderer, shadow, edge);
        paint::rounded(renderer, area, 0.0, paint::color(colors.face), Some(edge));
        for (index, item) in self.items.iter().enumerate() {
            self.draw_row(renderer, index, item);
        }
    }
}
