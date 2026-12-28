// The gallery: every control pewter-ui has so far, side by side in the four
// looks. It is how you check by eye that a control is right.

mod first;
mod second;

use pewter_ui::{BuiltInLook, Element, Limits, Look, column, row, toggle_button};

const WINDOW_WIDTH: f32 = 1200.0;
const WINDOW_HEIGHT: f32 = 1040.0;
const PERCENT: Limits = Limits {
    min: 0.0,
    max: 100.0,
    step: 10.0,
};

struct Gallery {
    looks: Vec<Look>,
    presses: u32,
    checked: bool,
    volume: f32,
    page: usize,
    open: bool,
    typed: String,
    drive: usize,
    /// Which page of controls is showing.
    second_page: bool,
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
    ShowSecondPage(bool),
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
        // `pewter-gallery 2` starts on the second page.
        second_page: std::env::args().nth(1).as_deref() == Some("2"),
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
        Message::ShowSecondPage(second) => gallery.second_page = second,
        Message::PickSize(size) => gallery.size = size,
        Message::Command(command) => gallery.command = command,
    }
}

/// The two buttons under the panels that switch pages.
fn page_switch<'a>(look: &Look, second: bool) -> Element<'a, Message> {
    row(vec![
        toggle_button(look, "First page", !second)
            .on_press(Message::ShowSecondPage(false))
            .into(),
        toggle_button(look, "Second page", second)
            .on_press(Message::ShowSecondPage(true))
            .into(),
    ])
}

fn view(gallery: &Gallery) -> Element<'_, Message> {
    let mut panels = Vec::new();
    for look in &gallery.looks {
        panels.push(if gallery.second_page {
            second::one_look(gallery, look)
        } else {
            first::one_look(gallery, look)
        });
    }
    let mut items = vec![row(panels)];
    if let Some(look) = gallery.looks.first() {
        items.push(page_switch(look, gallery.second_page));
    }
    column(items)
}

fn main() {
    if let Err(error) = pewter_ui::run(start, update, view, WINDOW_WIDTH, WINDOW_HEIGHT) {
        eprintln!("The gallery could not start: {error}");
        std::process::exit(1);
    }
}
