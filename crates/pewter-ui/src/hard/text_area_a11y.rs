// What a screen reader is told about a multi-line text box: the whole contents
// as one run of characters, and the caret as a position in it.

use iced::Rectangle;
use iced::widget::text_editor::{Content, Position};
use iced_accessibility::accesskit::{
    Action, Node, NodeId, Rect, Role, TextPosition, TextSelection,
};
use iced_accessibility::{A11yId, A11yNode, A11yTree};

use super::Ids;

/// How many characters come before `position`. The toolkit counts a column in
/// bytes, and screen readers count characters. A line break counts as one.
fn character_index(lines: &[String], position: Position) -> usize {
    let above: usize = lines
        .iter()
        .take(position.line)
        .map(|line| line.chars().count() + 1)
        .sum();
    let across = lines.get(position.line).map_or(0, |line| {
        line.char_indices()
            .take_while(|(byte, _)| *byte < position.column)
            .count()
    });
    above + across
}

pub fn describe(name: &str, content: &Content, ids: &Ids, area: Rectangle) -> A11yTree {
    let bounds = Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    );
    let lines: Vec<String> = content.lines().map(|line| line.text.to_string()).collect();
    let words = lines.join("\n");

    let mut run = Node::new(Role::TextRun);
    run.set_bounds(bounds);
    let lengths: Vec<u8> = words
        .chars()
        .map(|letter| letter.len_utf8() as u8)
        .collect();
    run.set_character_lengths(lengths);
    run.set_value(words);

    let mut node = Node::new(Role::MultilineTextInput);
    node.set_label(name.to_string());
    node.set_bounds(bounds);
    let contents = NodeId::from(A11yId::from(ids.contents.clone()));
    let position = |at| TextPosition {
        node: contents,
        character_index: character_index(&lines, at),
    };
    let cursor = content.cursor();
    node.set_text_selection(TextSelection {
        anchor: position(cursor.selection.unwrap_or(cursor.position)),
        focus: position(cursor.position),
    });
    node.add_action(Action::Focus);

    let run = A11yNode::new(run, ids.contents.clone());
    let children = A11yTree::node_with_child_tree(run, A11yTree::default());
    A11yTree::node_with_child_tree(A11yNode::new(node, ids.area.clone()), children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caret_is_counted_in_characters_across_lines() {
        let lines = vec!["né".to_string(), "ok".to_string()];
        let at = |line, column| character_index(&lines, Position { line, column });
        // "é" is two bytes but one character.
        assert_eq!(at(0, 3), 2);
        assert_eq!(at(1, 0), 3);
        assert_eq!(at(1, 2), 5);
    }
}
