// The third page of the gallery: grids, pickers, trees, and split views.

use pewter_ui::{
    Color, Element, Look, TreeRow, color_picker, column, date_picker, glyphs, icon_field,
    icon_grid, label, panel, split_view, text_area, tree_list,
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

const DESKTOP: [(&[&str], &str); 3] = [
    (glyphs::FOLDER, "Mail"),
    (glyphs::DOCUMENT, "List"),
    (glyphs::FOLDER, "Music"),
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

/// The rows of the tree that can be seen, given which folders are open.
fn rows(folders: [bool; 2]) -> Vec<TreeRow> {
    let row = |name: &str, depth, open| TreeRow {
        name: name.to_string(),
        depth,
        open,
    };
    let [documents, pictures] = folders;
    let mut rows = vec![row("Documents", 0, Some(documents))];
    if documents {
        rows.push(row("Letter", 1, None));
        rows.push(row("Recipe", 1, None));
    }
    rows.push(row("Pictures", 0, Some(pictures)));
    if pictures {
        rows.push(row("Cat", 1, None));
    }
    rows
}

/// Opens or closes the folder shown on row `row`.
pub fn toggle(folders: &mut [bool; 2], row: usize) {
    let name = rows(*folders).get(row).map(|row| row.name.clone());
    let [documents, pictures] = folders;
    match name.as_deref() {
        Some("Documents") => *documents = !*documents,
        Some("Pictures") => *pictures = !*pictures,
        _ => {}
    }
}

fn shapes<'a>(gallery: &'a Gallery, look: &Look) -> Vec<Element<'a, Message>> {
    let tree = rows(gallery.folders);
    let branch = tree.get(gallery.branch).map_or("", |row| row.name.as_str());
    let words = format!("Branch: {branch}");
    let panes = [label(look, "Left side"), label(look, "Right side")];
    vec![
        tree_list(look, "Folders", tree, gallery.branch, Message::Tree),
        label(look, &words),
        split_view(
            look,
            "Divider",
            (220.0, 50.0),
            gallery.split,
            Message::MoveSplit,
            panes,
        ),
        text_area(look, "Notes", &gallery.notes, 60.0, Message::EditNotes),
        icon_field(look, "Desktop", &DESKTOP, 3, &gallery.marked, Message::Mark),
        label(look, &format!("{} marked", gallery.marked.len())),
    ]
}

pub fn one_look<'a>(gallery: &'a Gallery, look: &Look) -> Element<'a, Message> {
    let mut items = vec![label(look, &look.name)];
    items.extend(pickers(gallery, look));
    items.extend(shapes(gallery, look));
    panel(look, column(items))
}
