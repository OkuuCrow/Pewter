// The gallery: every control pewter-ui has so far, side by side in the four
// looks. It is how you check by eye that a control is right.

use pewter_ui::{
    BuiltInLook, Check, Element, Limits, Look, Preview, button, checkbox, column, default_button,
    disclosure, group_box, label, panel, progress_bar, radio, row, slider, stepper, tab,
    tick_slider, toggle_button,
};

const WINDOW_WIDTH: f32 = 1200.0;
const WINDOW_HEIGHT: f32 = 760.0;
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
}

#[derive(Debug, Clone)]
enum Message {
    Pressed,
    ToggleChecked,
    SetVolume(f32),
    ShowPage(usize),
    ToggleOpen,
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
    }
}

fn update(gallery: &mut Gallery, message: Message) {
    match message {
        Message::Pressed => gallery.presses += 1,
        Message::ToggleChecked => gallery.checked = !gallery.checked,
        Message::SetVolume(volume) => gallery.volume = volume,
        Message::ShowPage(page) => gallery.page = page,
        Message::ToggleOpen => gallery.open = !gallery.open,
    }
}

/// The five states of a push button.
fn button_states<'a>(look: &Look) -> Element<'a, Message> {
    let states = [
        ("Hover", Preview::Hover),
        ("Pressed", Preview::Pressed),
        ("Focused", Preview::Focused),
    ];
    let mut shown = Vec::new();
    for (name, preview) in states {
        let control = button(look, name)
            .on_press(Message::Pressed)
            .preview(preview);
        shown.push(control.into());
    }
    row(shown)
}

fn buttons<'a>(look: &Look, presses: u32) -> Vec<Element<'a, Message>> {
    vec![
        row(vec![
            button(look, "Button").on_press(Message::Pressed).into(),
            default_button(look, "Default")
                .on_press(Message::Pressed)
                .into(),
            button(look, "Disabled").into(),
        ]),
        button_states(look),
        row(vec![
            toggle_button(look, "Off", false)
                .on_press(Message::Pressed)
                .into(),
            toggle_button(look, "On", true)
                .on_press(Message::Pressed)
                .into(),
            label(look, &format!("Pressed {presses} times")),
        ]),
    ]
}

fn marks<'a>(look: &Look, checked: bool) -> Vec<Element<'a, Message>> {
    let live = if checked { Check::On } else { Check::Off };
    vec![
        checkbox(look, "Click me", live)
            .on_press(Message::ToggleChecked)
            .into(),
        checkbox(look, "Not checked", Check::Off)
            .on_press(Message::Pressed)
            .into(),
        checkbox(look, "Some of them", Check::Mixed)
            .on_press(Message::Pressed)
            .into(),
        checkbox(look, "Disabled", Check::On).into(),
        radio(look, "Picked", true)
            .on_press(Message::Pressed)
            .into(),
        radio(look, "Not picked", false)
            .on_press(Message::Pressed)
            .into(),
        radio(look, "Disabled", false).into(),
    ]
}

fn tabs<'a>(look: &Look, page: usize) -> Element<'a, Message> {
    let mut shown = Vec::new();
    for (index, name) in ["Looks", "Fonts", "Sounds"].into_iter().enumerate() {
        let control = tab(look, name, index == page).on_press(Message::ShowPage(index));
        shown.push(control.into());
    }
    row(shown)
}

fn numbers<'a>(look: &Look, volume: f32) -> Element<'a, Message> {
    let items = vec![
        slider(look, "Volume", volume, PERCENT)
            .on_change(Message::SetVolume)
            .into(),
        tick_slider(look, "Balance", volume, PERCENT)
            .on_change(Message::SetVolume)
            .into(),
        slider(look, "Locked", 30.0, PERCENT).into(),
        row(vec![
            label(look, &format!("{volume} percent")),
            stepper(look, "Volume steps", volume, PERCENT)
                .on_change(Message::SetVolume)
                .into(),
        ]),
    ];
    group_box(look, "Sound", column(items))
}

fn details<'a>(look: &Look, open: bool) -> Element<'a, Message> {
    let mut items = vec![
        disclosure(look, "More details", open)
            .on_press(Message::ToggleOpen)
            .into(),
    ];
    if open {
        items.push(label(look, "Here they are."));
    }
    column(items)
}

fn one_look<'a>(gallery: &Gallery, look: &Look) -> Element<'a, Message> {
    let mut items = vec![label(look, &look.name)];
    items.extend(buttons(look, gallery.presses));
    items.extend(marks(look, gallery.checked));
    items.push(progress_bar(look, "Copying", 0.7));
    items.push(tabs(look, gallery.page));
    items.push(numbers(look, gallery.volume));
    items.push(details(look, gallery.open));
    panel(look, column(items))
}

fn view(gallery: &Gallery) -> Element<'_, Message> {
    let mut panels = Vec::new();
    for look in &gallery.looks {
        panels.push(one_look(gallery, look));
    }
    row(panels)
}

fn main() {
    if let Err(error) = pewter_ui::run(start, update, view, WINDOW_WIDTH, WINDOW_HEIGHT) {
        eprintln!("The gallery could not start: {error}");
        std::process::exit(1);
    }
}
