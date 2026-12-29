// The gallery: every control pewter-ui has so far, side by side in the four
// looks. It is how you check by eye that a control is right.

mod first;
mod second;
mod third;

use pewter_ui::{
    BuiltInLook, Element, Limits, Look, Month, TextContent, TextEdit, TreeAsk, column, day_of, row,
    set_right_to_left, toggle_button,
};

const WINDOW_WIDTH: f32 = 1200.0;
const WINDOW_HEIGHT: f32 = 1040.0;
const PERCENT: Limits = Limits {
    min: 0.0,
    max: 100.0,
    step: 10.0,
};

struct Gallery {
    /// Stops the animations, so picture tests always see the same frame.
    still: bool,
    looks: Vec<Look>,
    presses: u32,
    checked: bool,
    volume: f32,
    page: usize,
    open: bool,
    typed: String,
    drive: usize,
    /// Which page of controls is showing, counting from 1.
    shown_page: u8,
    icon: Option<usize>,
    color: usize,
    month: Month,
    day: Option<u8>,
    /// Which folders of the tree are open, and which row is picked.
    folders: [bool; 2],
    branch: usize,
    widths: [f32; 2],
    sorted: (usize, bool),
    split: f32,
    notes: TextContent,
    marked: Vec<usize>,
    /// The row chosen in the pop-up menu.
    size: usize,
    /// The last command picked from the menu.
    command: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Pressed,
    ToggleChecked,
    SetVolume(f32),
    ShowPage(usize),
    ToggleOpen,
    Typed(String),
    PickDrive(usize),
    ShowGalleryPage(u8),
    PickIcon(usize),
    PickColor(usize),
    ShowMonth(Month),
    PickDay(usize),
    Tree(TreeAsk),
    MoveSplit(f32),
    EditNotes(TextEdit),
    Mark(Vec<usize>),
    PickSize(usize),
    Command(usize),
}

fn start() -> Gallery {
    let mut looks = Vec::new();
    for built_in in BuiltInLook::ALL {
        match built_in.load() {
            Ok(look) => looks.push(look),
            Err(error) => eprintln!("{error}"),
        }
    }
    Gallery {
        // `pewter-gallery 1 ltr still`
        still: std::env::args().nth(3).as_deref() == Some("still"),
        looks,
        presses: 0,
        checked: true,
        volume: 60.0,
        page: 0,
        open: false,
        typed: String::new(),
        drive: 0,
        size: 1,
        command: 0,
        // `pewter-gallery 2` starts on the second page, and so on.
        shown_page: std::env::args()
            .nth(1)
            .and_then(|page| page.parse().ok())
            .unwrap_or(1),
        icon: None,
        color: 0,
        month: Month {
            year: 2026,
            month: 12,
        },
        day: None,
        folders: [true, false],
        branch: 0,
        widths: [140.0, 80.0],
        sorted: (0, true),
        split: 90.0,
        marked: Vec::new(),
        notes: TextContent::with_text("Dear diary,\nit works."),
    }
}

fn update(gallery: &mut Gallery, message: Message) {
    match message {
        Message::Pressed => gallery.presses += 1,
        Message::ToggleChecked => gallery.checked = !gallery.checked,
        Message::SetVolume(volume) => gallery.volume = volume,
        Message::ShowPage(page) => gallery.page = page,
        Message::ToggleOpen => gallery.open = !gallery.open,
        Message::Typed(words) => gallery.typed = words,
        Message::PickDrive(drive) => gallery.drive = drive,
        Message::ShowGalleryPage(page) => gallery.shown_page = page,
        Message::PickIcon(icon) => gallery.icon = Some(icon),
        Message::PickColor(color) => gallery.color = color,
        Message::ShowMonth(month) => {
            gallery.month = month;
            gallery.day = None;
        }
        Message::PickDay(square) => gallery.day = day_of(gallery.month, square),
        Message::Tree(TreeAsk::Pick(row)) => gallery.branch = row,
        Message::Tree(TreeAsk::Toggle(row)) => third::toggle(gallery, row),
        Message::Tree(TreeAsk::Sort(column, up)) => gallery.sorted = (column, up),
        Message::Tree(TreeAsk::Resize(column, width)) => {
            if let Some(slot) = gallery.widths.get_mut(column) {
                *slot = width;
            }
        }
        Message::MoveSplit(left) => gallery.split = left,
        Message::EditNotes(edit) => gallery.notes.perform(edit),
        Message::Mark(marked) => gallery.marked = marked,
        Message::PickSize(size) => gallery.size = size,
        Message::Command(command) => gallery.command = command,
    }
}

/// The buttons under the panels that switch pages.
fn page_switch<'a>(look: &Look, shown: u8) -> Element<'a, Message> {
    let pages = [(1, "First page"), (2, "Second page"), (3, "Third page")];
    let mut buttons = Vec::new();
    for (page, name) in pages {
        let button = toggle_button(look, name, page == shown);
        buttons.push(button.on_press(Message::ShowGalleryPage(page)).into());
    }
    row(buttons)
}

fn view(gallery: &Gallery) -> Element<'_, Message> {
    let mut panels = Vec::new();
    for look in &gallery.looks {
        panels.push(match gallery.shown_page {
            2 => second::one_look(gallery, look),
            3 => third::one_look(gallery, look),
            _ => first::one_look(gallery, look),
        });
    }
    let mut items = vec![row(panels)];
    if let Some(look) = gallery.looks.first() {
        items.push(page_switch(look, gallery.shown_page));
    }
    column(items)
}

fn main() {
    // `pewter-gallery 1 rtl` draws the first page for right-to-left reading.
    set_right_to_left(std::env::args().nth(2).as_deref() == Some("rtl"));
    if let Err(error) = pewter_ui::run(start, update, view, WINDOW_WIDTH, WINDOW_HEIGHT) {
        eprintln!("The gallery could not start: {error}");
        std::process::exit(1);
    }
}
