// The first page of the gallery: buttons, marks, bars, sliders, and fields.

use pewter_ui::{
    Check, Element, Look, Preview, busy_bar, button, checkbox, column, default_button, disclosure,
    group_box, label, level_meter, list, panel, password_field, progress_bar, radio, row,
    search_field, slider, spinner, stepper, tabs, text_field, tick_slider, toggle_button,
};

use super::{Gallery, Message, PERCENT};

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

fn pages<'a>(look: &Look, page: usize) -> Element<'a, Message> {
    let names = ["Looks", "Fonts", "Sounds"];
    let words = format!("The {} page", names.get(page).unwrap_or(&""));
    let content = label(look, &words);
    tabs(look, "Settings", &names, page, Message::ShowPage, content)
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
        // The stepper comes first: after a number that grows wider, it would
        // slide out from under the mouse while being held.
        row(vec![
            stepper(look, "Volume steps", volume, PERCENT)
                .on_change(Message::SetVolume)
                .into(),
            label(look, &format!("{volume} percent")),
        ]),
    ];
    group_box(look, "Sound", column(items))
}

fn fields<'a>(look: &Look, typed: &str) -> Element<'a, Message> {
    column(vec![
        text_field(look, "Name", typed)
            .placeholder("Your name")
            .on_input(Message::Typed)
            .into(),
        password_field(look, "Password", typed)
            .on_input(Message::Typed)
            .into(),
        search_field(look, "Find", "").into(),
    ])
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

pub fn one_look<'a>(gallery: &Gallery, look: &Look) -> Element<'a, Message> {
    let mut items = vec![label(look, &look.name)];
    items.extend(buttons(look, gallery.presses));
    items.extend(marks(look, gallery.checked));
    items.push(progress_bar(look, "Copying", 0.7));
    // Frozen, so that picture tests always see the same frame.
    items.push(row(vec![
        busy_bar(look, "Looking").still(true).into(),
        spinner(look, "Loading").still(true).into(),
    ]));
    items.push(level_meter(look, "Microphone", 0.45));
    items.push(pages(look, gallery.page));
    items.push(numbers(look, gallery.volume));
    items.push(fields(look, &gallery.typed));
    items.push(details(look, gallery.open));
    let drives = ["Main Drive", "Games", "Orange Stick"];
    items.push(
        list(look, "Drives", &drives, gallery.drive)
            .on_pick(Message::PickDrive)
            .into(),
    );
    panel(look, column(items))
}
