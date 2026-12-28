// The second page of the gallery: scroll views and the controls after them.

use pewter_ui::{Element, Look, column, label, panel, scroll_view};

use super::{Gallery, Message};

fn lines<'a>(look: &Look) -> Element<'a, Message> {
    let mut items = Vec::new();
    for number in 1..=20 {
        items.push(label(look, &format!("Line number {number}")));
    }
    column(items)
}

pub fn one_look<'a>(_gallery: &Gallery, look: &Look) -> Element<'a, Message> {
    let items = vec![
        label(look, &look.name),
        scroll_view(look, "Lines", 150.0, lines(look)),
    ];
    panel(look, column(items))
}
