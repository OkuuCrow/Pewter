// How a text field looks: it sets up the toolkit's field with the current
// look's colors and sizes. text_field.rs calls this.

use iced::widget::text_input;
use iced::{Border, Element, Length, Padding};
use pewter_theme::{Look, metrics};

use super::{Purpose, TextField};
use crate::direction::right_to_left;
use crate::fonts;
use crate::hard::paint;

const WIDTH: f32 = 180.0;
const SIDE_PADDING: f32 = 6.0;
/// The height of a line of text, as a multiple of its size.
const LINE: f32 = 1.3;

fn colors(look: &Look, status: text_input::Status) -> text_input::Style {
    let colors = look.colors;
    let disabled = matches!(status, text_input::Status::Disabled);
    let focused = matches!(status, text_input::Status::Focused { .. });
    let hovered = matches!(status, text_input::Status::Hovered);
    let edge = if disabled {
        look.disabled_ink()
    } else if focused {
        colors.accent
    } else if hovered {
        colors.accent_dark
    } else {
        colors.edge
    };
    let background = if disabled { colors.face } else { colors.paper };
    let ink = if disabled {
        look.disabled_ink()
    } else {
        colors.ink
    };
    text_input::Style {
        background: paint::color(background).into(),
        border: Border {
            color: paint::color(edge),
            width: 1.0,
            radius: 0.0.into(),
        },
        icon: paint::color(ink),
        placeholder: paint::color(colors.dim),
        value: paint::color(ink),
        selection: paint::color(colors.accent_light),
    }
}

/// The toolkit's text field, dressed for Pewter.
pub fn input<'a, Message: Clone + 'a>(field: &TextField<Message>) -> Element<'a, Message> {
    let look = field.look.clone();
    let style = fonts::body(&look);
    let vertical = ((metrics::FIELD_HEIGHT - style.size * LINE) / 2.0).max(0.0);
    let mut input = iced::widget::text_input(&field.placeholder, &field.value)
        .secure(field.purpose == Purpose::Password)
        .font(style.font)
        .size(style.size)
        .width(Length::Fixed(WIDTH))
        .align_x(if right_to_left() {
            iced::alignment::Horizontal::Right
        } else {
            iced::alignment::Horizontal::Left
        })
        .padding(Padding::from([vertical, SIDE_PADDING]))
        .style(move |_theme, status| colors(&look, status));
    if let Some(on_input) = field.on_input {
        input = input.on_input(on_input);
    }
    if let Some(message) = &field.on_submit {
        input = input.on_submit(message.clone());
    }
    input.into()
}
