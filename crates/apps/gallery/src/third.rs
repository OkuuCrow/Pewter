// The third page of the gallery: grids, pickers, trees, and split views.

use pewter_ui::{
    Color, Element, Look, color_picker, column, date_picker, glyphs, icon_grid, label, panel,
};

use super::{Gallery, Message};

const COLORS: [(&str, Color); 8] = [
    ("Black", rgb(0x00, 0x00, 0x00)),
    ("Gray", rgb(0x80, 0x80, 0x80)),
    ("White", rgb(0xff, 0xff, 0xff)),
    ("Red", rgb(0xc0, 0x39, 0x2b)),
    ("Orange", rgb(0xe0, 0x8a, 0x1a)),
    ("Green", rgb(0x3a, 0x8a, 0x4a)),
    ("Blue", rgb(0x2a, 0x5d, 0xb0)),
    ("Plum", rgb(0x7a, 0x3b, 0x69)),
];

const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color { red, green, blue }
}

fn pickers<'a>(gallery: &Gallery, look: &Look) -> Vec<Element<'a, Message>> {
    let icons = [
        (glyphs::FOLDER, "Work"),
        (glyphs::DOCUMENT, "Notes"),
        (glyphs::FOLDER, "Games"),
    ];
    let color = COLORS.get(gallery.color).map_or("", |(name, _)| name);
    let day = gallery
        .day
        .map_or("none".to_string(), |day| day.to_string());
    vec![
        icon_grid(look, "Files", &icons, 3, gallery.icon, Message::PickIcon),
        color_picker(look, "Color", &COLORS, gallery.color, Message::PickColor),
        label(look, &format!("Color: {color}")),
        date_picker(
            look,
            gallery.month,
            gallery.day,
            Message::ShowMonth,
            Message::PickDay,
        ),
        label(look, &format!("Day: {day}")),
    ]
}

pub fn one_look<'a>(gallery: &Gallery, look: &Look) -> Element<'a, Message> {
    let mut items = vec![label(look, &look.name)];
    items.extend(pickers(gallery, look));
    panel(look, column(items))
}
