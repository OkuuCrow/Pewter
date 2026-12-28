// The third page of the gallery: grids, pickers, trees, and split views.

use pewter_ui::{
    Color, Column, Columns, Element, Look, TreeRow, color_picker, column, date_picker, glyphs,
    icon_field, icon_grid, label, panel, split_view, text_area, tree_list,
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

/// A file in the pretend folders: its name and its size in kilobytes.
type File = (&'static str, u16);

const DOCUMENTS: [File; 2] = [("Letter", 12), ("Recipe", 3)];
const PICTURES: [File; 1] = [("Cat", 240)];

fn row(name: &str, depth: u8, open: Option<bool>, size: String) -> TreeRow {
    TreeRow {
        name: name.to_string(),
        depth,
        open,
        cells: vec![size],
    }
}

/// The rows of the tree that can be seen, in the chosen order. A real app
/// would sort its own files the same way.
fn rows(folders: [bool; 2], sorted: (usize, bool)) -> Vec<TreeRow> {
    let (column, smallest_first) = sorted;
    let mut rows = Vec::new();
    let mut names = [("Documents", &DOCUMENTS[..]), ("Pictures", &PICTURES[..])];
    if !smallest_first && column == 0 {
        names.reverse();
    }
    for (folder, files) in names {
        let [documents, pictures] = folders;
        let open = if folder == "Documents" {
            documents
        } else {
            pictures
        };
        rows.push(row(folder, 0, Some(open), String::new()));
        if !open {
            continue;
        }
        let mut files = files.to_vec();
        files.sort_by_key(|(name, size)| (if column == 1 { *size } else { 0 }, *name));
        if !smallest_first {
            files.reverse();
        }
        for (name, size) in files {
            rows.push(row(name, 1, None, format!("{size} KB")));
        }
    }
    rows
}

/// Opens or closes the folder shown on row `row`.
pub fn toggle(gallery: &mut Gallery, row: usize) {
    let shown = rows(gallery.folders, gallery.sorted);
    let name = shown.get(row).map(|row| row.name.as_str());
    let [documents, pictures] = &mut gallery.folders;
    match name {
        Some("Documents") => *documents = !*documents,
        Some("Pictures") => *pictures = !*pictures,
        _ => {}
    }
}

fn columns(gallery: &Gallery) -> Columns {
    let [name, size] = gallery.widths;
    let column = |title: &str, width| Column {
        title: title.to_string(),
        width,
    };
    Columns {
        list: vec![column("Name", name), column("Size", size)],
        sorted: gallery.sorted,
    }
}

fn shapes<'a>(gallery: &'a Gallery, look: &Look) -> Vec<Element<'a, Message>> {
    let tree = rows(gallery.folders, gallery.sorted);
    let branch = tree.get(gallery.branch).map_or("", |row| row.name.as_str());
    let words = format!("Branch: {branch}");
    let panes = [label(look, "Left side"), label(look, "Right side")];
    vec![
        tree_list(
            look,
            "Folders",
            tree,
            columns(gallery),
            gallery.branch,
            Message::Tree,
        ),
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
