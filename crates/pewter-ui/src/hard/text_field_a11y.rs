// What a screen reader is told about a text field. It reads text in "runs", so
// the contents are a child node that lists each character's length, and the
// caret is a position inside that child.

use iced::Rectangle;
use iced::widget::text_input;
use iced_accessibility::accesskit::{
    Action, Node, NodeId, Rect, Role, TextPosition, TextSelection,
};
use iced_accessibility::{A11yId, A11yNode, A11yTree};

use super::{Ids, Purpose, State, TextField};

/// The contents as a screen reader may hear them: passwords become dots.
fn spoken(purpose: Purpose, value: &str) -> String {
    if purpose == Purpose::Password {
        return "•".repeat(value.chars().count());
    }
    value.to_string()
}

/// How many bytes each character (as the eye sees one) takes.
fn character_lengths(value: &text_input::Value) -> Vec<u8> {
    let mut lengths = Vec::new();
    for index in 0..value.len() {
        let bytes = value.select(index, index + 1).to_string().len();
        lengths.push(u8::try_from(bytes).unwrap_or(u8::MAX));
    }
    lengths
}

/// The selected part, or the caret, as positions in the contents.
fn selection(state: &State, value: &text_input::Value, contents: NodeId) -> TextSelection {
    let (start, end) = match state.cursor().state(value) {
        text_input::cursor::State::Index(index) => (index, index),
        text_input::cursor::State::Selection { start, end } => (start, end),
    };
    let position = |character_index| TextPosition {
        node: contents,
        character_index,
    };
    TextSelection {
        anchor: position(start),
        focus: position(end),
    }
}

pub fn describe<Message>(
    field: &TextField<Message>,
    ids: &Ids,
    state: &State,
    area: Rectangle,
) -> A11yTree {
    let bounds = Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    );
    let words = spoken(field.purpose, &field.value);
    let value = text_input::Value::new(&words);

    let mut run = Node::new(Role::TextRun);
    run.set_bounds(bounds);
    run.set_character_lengths(character_lengths(&value));
    run.set_value(words);

    let mut node = Node::new(match field.purpose {
        Purpose::Text => Role::TextInput,
        Purpose::Password => Role::PasswordInput,
        Purpose::Search => Role::SearchInput,
    });
    node.set_label(field.name.clone());
    node.set_bounds(bounds);
    let contents = NodeId::from(A11yId::from(ids.contents.clone()));
    node.set_text_selection(selection(state, &value, contents));
    if field.on_input.is_some() {
        node.add_action(Action::Focus);
    } else {
        node.set_disabled();
    }

    let run = A11yNode::new(run, ids.contents.clone());
    let children = A11yTree::node_with_child_tree(run, A11yTree::default());
    A11yTree::node_with_child_tree(A11yNode::new(node, ids.field.clone()), children)
}
