// The functions apps call to make controls. Each one is short: the drawing and
// input handling live in hard/pressable.rs and hard/progress.rs.

use iced::widget::text_editor::{Action as TextEdit, Content as TextContent};
use iced::widget::{Column, Row, container};
use iced::{Element, Length};
use pewter_theme::Look;

use crate::direction::right_to_left;
use crate::hard::busy::{Busy, Shape};
use crate::hard::disabled::Disabled;
use crate::hard::frame::{Frame, Kind as FrameKind};
use crate::hard::group_box::GroupBox;
use crate::hard::hover::{Extra, Hover};
use crate::hard::label::Label;
use crate::hard::list::List;
use crate::hard::menu_button::MenuButton;
use crate::hard::paint;
use crate::hard::pressable::{Check, Kind, Pressable};
use crate::hard::progress::ProgressBar;
use crate::hard::range::{Range, Style};
use crate::hard::range_math::Limits;
use crate::hard::scroll::ScrollView;
use crate::hard::split::Split;
use crate::hard::tab_page::TabPage;
use crate::hard::text_area::TextArea;
use crate::hard::text_field::{Purpose, TextField};
use crate::hard::tree_columns::Columns;
use crate::hard::tree_list::{TreeAsk, TreeList, TreeRow};

/// A push button. It is disabled until `.on_press(..)` is added.
pub fn button<'a, Message: 'a>(look: &Look, name: &str) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Button, name)
}

/// The button that Enter would press. It gets an accent ring around it.
pub fn default_button<'a, Message: 'a>(look: &Look, name: &str) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::DefaultButton, name)
}

/// A small square button showing one of the pictures in `glyphs`. The name is
/// what a screen reader says, so give it one.
pub fn icon_button<'a, Message: 'a>(
    look: &Look,
    name: &str,
    glyph: &'static [&'static str],
) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Icon(glyph), name)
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

/// A row of tabs over the page belonging to the chosen one. `on_pick` is sent
/// the number of the tab that was pressed.
pub fn tabs<'a, Message: Clone + 'a>(
    look: &Look,
    name: &str,
    names: &[&str],
    chosen: usize,
    on_pick: fn(usize) -> Message,
    page: Element<'a, Message>,
) -> Element<'a, Message> {
    let mut row = Vec::new();
    for (index, tab_name) in names.iter().enumerate() {
        let tab = Pressable::new(look, Kind::Tab(index == chosen), tab_name);
        row.push(tab.on_press(on_pick(index)).into());
    }
    let row = reading_order(Row::with_children(row).spacing(3).into());
    TabPage::new(look, name, on_pick, row, page).into()
}

/// A triangle with words, for showing and hiding what is under it.
pub fn disclosure<'a, Message: 'a>(look: &Look, name: &str, open: bool) -> Pressable<'a, Message> {
    Pressable::new(look, Kind::Disclosure(open), name)
}

/// A slider. It is disabled until `.on_change(..)` is added.
pub fn slider<Message>(look: &Look, name: &str, value: f32, limits: Limits) -> Range<Message> {
    Range::new(look, Style::Slider, name, value, limits)
}

/// A slider with a mark under each step.
pub fn tick_slider<Message>(look: &Look, name: &str, value: f32, limits: Limits) -> Range<Message> {
    Range::new(look, Style::SliderWithTicks, name, value, limits)
}

/// Two small arrows that count up and down. Show the number beside it.
pub fn stepper<Message>(look: &Look, name: &str, value: f32, limits: Limits) -> Range<Message> {
    Range::new(look, Style::Stepper, name, value, limits)
}

/// A titled frame around related controls.
pub fn group_box<'a, Message: 'a>(
    look: &Look,
    name: &str,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    GroupBox::new(look, name, content).into()
}

/// A one line text field. It is disabled until `.on_input(..)` is added.
pub fn text_field<Message: Clone>(look: &Look, name: &str, value: &str) -> TextField<Message> {
    TextField::new(look, Purpose::Text, name, value)
}

/// A text field that hides what is typed.
pub fn password_field<Message: Clone>(look: &Look, name: &str, value: &str) -> TextField<Message> {
    TextField::new(look, Purpose::Password, name, value)
}

/// A text field for searching.
pub fn search_field<Message: Clone>(look: &Look, name: &str, value: &str) -> TextField<Message> {
    TextField::new(look, Purpose::Search, name, value).placeholder("Search")
}

/// A list of rows with one picked. Add `.on_pick(..)` to let it change.
pub fn list<'a, Message: 'a>(
    look: &Look,
    name: &str,
    rows: &[&str],
    picked: usize,
) -> List<'a, Message> {
    List::new(look, name, rows, picked)
}

/// A progress bar. `done` runs from 0.0 (nothing) to 1.0 (finished).
pub fn progress_bar<'a, Message: 'a>(look: &Look, name: &str, done: f32) -> Element<'a, Message> {
    Element::new(ProgressBar::new(look, name, done))
}

/// Moving stripes: work is going on and nobody knows how long it will take.
pub fn busy_bar(look: &Look, name: &str) -> Busy {
    Busy::new(look, Shape::Stripes, name)
}

/// A small ring of dots that turns while something is loading.
pub fn spinner(look: &Look, name: &str) -> Busy {
    Busy::new(look, Shape::Spinner, name)
}

/// How strong something is right now, from 0.0 to 1.0.
pub fn level_meter<'a, Message: 'a>(look: &Look, name: &str, level: f32) -> Element<'a, Message> {
    Element::new(ProgressBar::new(look, name, level).meter())
}

/// A window `height` tall onto taller content, with a scroll bar.
pub fn scroll_view<'a, Message: 'a>(
    look: &Look,
    name: &str,
    height: f32,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    ScrollView::new(look, name, height, content).into()
}

/// A button showing the chosen one of `items`, which opens a menu to change it.
/// A row written as "-" is a dividing line.
pub fn popup_menu<'a, Message: 'a>(
    look: &Look,
    name: &str,
    items: &[&str],
    chosen: usize,
    on_pick: fn(usize) -> Message,
) -> Element<'a, Message> {
    MenuButton::new(look, name, items, Some(chosen), on_pick).into()
}

/// A named button which opens a menu of commands.
pub fn menu<'a, Message: 'a>(
    look: &Look,
    name: &str,
    items: &[&str],
    on_pick: fn(usize) -> Message,
) -> Element<'a, Message> {
    MenuButton::new(look, name, items, None, on_pick).into()
}

/// Adds a note that appears when the mouse rests on `content`.
pub fn tooltip<'a, Message: 'a>(
    look: &Look,
    words: &str,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    Hover::new(look, Extra::Tooltip(words.to_string()), content).into()
}

/// Adds a menu that opens on `content` with the right mouse button, the menu
/// key, or Shift+F10.
pub fn context_menu<'a, Message: 'a>(
    look: &Look,
    items: &[&str],
    on_pick: fn(usize) -> Message,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let items = items.iter().map(|item| item.to_string()).collect();
    Hover::new(look, Extra::ContextMenu { items, on_pick }, content).into()
}

/// A list where rows can hold other rows. Pass only the rows that can be seen.
/// For columns with headings, give `columns`; `Columns::default()` has none.
pub fn tree_list<'a, Message: 'a>(
    look: &Look,
    name: &str,
    rows: Vec<TreeRow>,
    columns: Columns,
    picked: usize,
    on_ask: fn(TreeAsk) -> Message,
) -> Element<'a, Message> {
    TreeList::new(look, name, rows, picked, on_ask)
        .columns(columns)
        .into()
}

/// Two panes with a bar between them that can be dragged. `left` is how wide
/// the left pane is.
pub fn split_view<'a, Message: 'a>(
    look: &Look,
    name: &str,
    size: (f32, f32),
    left: f32,
    on_move: fn(f32) -> Message,
    panes: [Element<'a, Message>; 2],
) -> Element<'a, Message> {
    let size = iced::Size::new(size.0, size.1);
    Split::new(look, name, size, left, on_move, panes).into()
}

/// A box for several lines of text. The app owns `content`, and applies each
/// edit it is sent with `content.perform(edit)`.
pub fn text_area<'a, Message: Clone + 'a>(
    look: &Look,
    name: &str,
    content: &'a TextContent,
    height: f32,
    on_edit: fn(TextEdit) -> Message,
) -> Element<'a, Message> {
    TextArea::new(look, name, content, height, on_edit).into()
}

/// Switches `content` off: it ignores input, looks faded, and screen readers
/// are told it is unavailable.
pub fn disabled<'a, Message: 'a>(
    look: &Look,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    Disabled::new(look, content).into()
}

/// A strip of controls along the top of a window.
pub fn toolbar<'a, Message: 'a>(
    look: &Look,
    name: &str,
    items: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    Frame::new(look, FrameKind::Toolbar, name, row(items)).into()
}

/// A line of words along the bottom of a window, saying how things stand.
pub fn status_line<'a, Message: 'a>(look: &Look, words: &str) -> Element<'a, Message> {
    Frame::new(look, FrameKind::StatusLine, words, label(look, words)).into()
}

/// A box that says something and asks what to do about it.
pub fn alert<'a, Message: 'a>(
    look: &Look,
    title: &str,
    message: &str,
    buttons: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let inside = column(vec![label(look, title), label(look, message), row(buttons)]);
    Frame::new(look, FrameKind::Alert, title, inside).into()
}

/// An alert that hangs from the top of the window it is about.
pub fn sheet<'a, Message: 'a>(
    look: &Look,
    title: &str,
    message: &str,
    buttons: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let inside = column(vec![label(look, title), label(look, message), row(buttons)]);
    Frame::new(look, FrameKind::Sheet, title, inside).into()
}

/// Plain text in the look's heading font.
pub fn label<'a, Message: 'a>(look: &Look, words: &str) -> Element<'a, Message> {
    Label::new(look, words).into()
}

/// A raised gray area that holds other controls.
pub fn panel<'a, Message: 'a>(look: &Look, content: Element<'a, Message>) -> Element<'a, Message> {
    let face = paint::color(look.colors.face);
    container(content)
        .padding(14)
        .align_x(if right_to_left() {
            iced::alignment::Horizontal::Right
        } else {
            iced::alignment::Horizontal::Left
        })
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
    let row = Row::with_children(items)
        .spacing(10)
        .align_y(iced::Center)
        .into();
    reading_order(row)
}

/// Flips a row's parts when reading right to left.
pub(crate) fn reading_order<'a, Message: 'a>(row: Element<'a, Message>) -> Element<'a, Message> {
    if right_to_left() {
        crate::hard::hover::mirrored_row(row)
    } else {
        row
    }
}

/// Controls stacked top to bottom.
pub fn column<'a, Message: 'a>(items: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let side = if right_to_left() {
        iced::Right
    } else {
        iced::Left
    };
    Column::with_children(items)
        .spacing(12)
        .align_x(side)
        .into()
}
