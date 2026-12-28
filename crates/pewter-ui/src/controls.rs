// The functions apps call to make controls. Each one is short: the drawing and
// input handling live in hard/pressable.rs and hard/progress.rs.

use iced::widget::{Column, Row, container, text};
use iced::{Element, Length};
use pewter_theme::Look;

use crate::fonts;
use crate::hard::paint;
use crate::hard::pressable::{Check, Kind, Pressable};
use crate::hard::progress::ProgressBar;

/// A push button. It is disabled until `.on_press(..)` is added.
pub fn button<'a, Message: 'a>(look: &Look, name: &str) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Button, name)
}

/// The button that Enter would press. It gets an accent ring around it.
pub fn default_button<'a, Message: 'a>(look: &Look, name: &str) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::DefaultButton, name)
}

/// A button that stays pressed in while it is on.
pub fn toggle_button<'a, Message: 'a>(look: &Look, name: &str, on: bool) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Toggle(on), name)
}

pub fn checkbox<'a, Message: 'a>(look: &Look, name: &str, check: Check) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Checkbox(check), name)
}

pub fn radio<'a, Message: 'a>(look: &Look, name: &str, picked: bool) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Radio(picked), name)
}

/// A progress bar. `done` runs from 0.0 (nothing) to 1.0 (finished).
pub fn progress_bar<'a, Message: 'a>(look: &Look, name: &str, done: f32) -> Element<'a, Message> {
    Element::new(ProgressBar::new(look, name, done))
}

/// Plain text in the look's heading font.
pub fn label<'a, Message: 'a>(look: &Look, words: &str) -> Element<'a, Message> {
    let style = fonts::heading(look);
    text(words.to_string())
        .font(style.font)
        .size(style.size)
        .color(paint::color(look.colors.ink))
        .into()
}

/// A raised gray area that holds other controls.
pub fn panel<'a, Message: 'a>(look: &Look, content: Element<'a, Message>) -> Element<'a, Message> {
    let face = paint::color(look.colors.face);
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(face.into()),
            ..container::Style::default()
        })
        .into()
}

/// Controls side by side.
pub fn row<'a, Message: 'a>(items: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    Row::with_children(items)
        .spacing(10)
        .align_y(iced::Center)
        .into()
}

/// Controls stacked top to bottom.
pub fn column<'a, Message: 'a>(items: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    Column::with_children(items).spacing(12).into()
}
