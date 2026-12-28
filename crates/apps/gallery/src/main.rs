// The gallery: every control pewter-ui has so far, side by side in the four
// looks. It is how you check by eye that a control is right.

use pewter_ui::{
    BuiltInLook, Check, Element, Look, Preview, button, checkbox, column, default_button, label,
    panel, progress_bar, radio, row, toggle_button,
};

const WINDOW_WIDTH: f32 = 1200.0;
const WINDOW_HEIGHT: f32 = 500.0;

struct Gallery {
    looks: Vec<Look>,
    presses: u32,
    checked: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Pressed,
    ToggleChecked,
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
    }
}

fn update(gallery: &mut Gallery, message: Message) {
    match message {
        Message::Pressed => gallery.presses += 1,
        Message::ToggleChecked => gallery.checked = !gallery.checked,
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

fn one_look<'a>(gallery: &Gallery, look: &Look) -> Element<'a, Message> {
    let mut items = vec![label(look, &look.name)];
    items.extend(buttons(look, gallery.presses));
    items.extend(marks(look, gallery.checked));
    items.push(progress_bar(look, "Copying", 0.7));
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
