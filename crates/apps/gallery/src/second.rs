// The second page of the gallery: scroll views and the controls after them.

use pewter_ui::{
    Element, Look, alert, button, column, context_menu, default_button, disabled, glyphs,
    icon_button, label, list, menu, panel, popup_menu, scroll_view, sheet, status_line, tabs,
    toolbar, tooltip,
};

const COMMANDS: [&str; 4] = ["Open", "Duplicate", "-", "Get Info"];

use super::{Gallery, Message};

fn lines<'a>(look: &Look) -> Element<'a, Message> {
    let mut items = Vec::new();
    for number in 1..=20 {
        items.push(label(look, &format!("Line number {number}")));
    }
    // Out of sight until the view is scrolled, or Tab is pressed.
    let bottom = button(look, "Bottom").on_press(Message::Pressed);
    items.push(bottom.into());
    column(items)
}

fn menus<'a>(look: &Look, size: usize, command: usize) -> Vec<Element<'a, Message>> {
    let sizes = ["Small", "Medium", "Large"];
    let last = COMMANDS.get(command).unwrap_or(&"");
    vec![
        popup_menu(look, "Size", &sizes, size, Message::PickSize),
        menu(look, "File", &COMMANDS, Message::Command),
        context_menu(
            look,
            &COMMANDS,
            Message::Command,
            label(look, &format!("Last command: {last}")),
        ),
    ]
}

fn boxes<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    let press = |name| button(look, name).on_press(Message::Pressed);
    let answers = |yes| -> Vec<Element<'a, Message>> {
        vec![
            press("Cancel").into(),
            default_button(look, yes).on_press(Message::Pressed).into(),
        ]
    };
    vec![
        toolbar(
            look,
            "Tools",
            vec![
                tooltip(look, "Go to the folder above", press("Back").into()),
                press("New").into(),
                icon_button(look, "Previous", glyphs::BACK)
                    .on_press(Message::Pressed)
                    .into(),
                icon_button(look, "Add", glyphs::ADD).into(),
            ],
        ),
        alert(
            look,
            "Empty the Bucket?",
            "This cannot be undone.",
            answers("Empty"),
        ),
        sheet(
            look,
            "Save changes?",
            "Untitled was changed.",
            answers("Save"),
        ),
    ]
}

/// Controls that are switched off, to see that they can still be read.
fn switched_off<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    let menu = popup_menu(look, "Off menu", &["Unavailable"], 0, Message::PickSize);
    let names = ["One", "Two"];
    let page = label(look, "Off page");
    let pages = tabs(look, "Off tabs", &names, 0, Message::Command, page);
    let rows = list(look, "Off list", &["First", "Second"], 0).on_pick(Message::PickDrive);
    vec![
        disabled(look, menu),
        disabled(look, pages),
        disabled(look, rows.into()),
    ]
}

pub fn one_look<'a>(gallery: &Gallery, look: &Look) -> Element<'a, Message> {
    let mut items = vec![
        label(look, &look.name),
        scroll_view(look, "Lines", 150.0, lines(look)),
    ];
    items.extend(menus(look, gallery.size, gallery.command));
    items.extend(boxes(look));
    let presses = format!("{} presses so far", gallery.presses);
    items.push(status_line(look, &presses));
    items.extend(switched_off(look));
    panel(look, column(items))
}
