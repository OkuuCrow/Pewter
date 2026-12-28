// What a screen reader is told about a clickable control: its role (button,
// checkbox, radio), its name, and whether it is on or disabled.

use iced::Rectangle;
use iced::advanced::widget::Id;
use iced_accessibility::accesskit::{Action, Node, Rect, Role, Toggled};
use iced_accessibility::{A11yNode, A11yTree};

use super::{Check, Kind};

fn role_and_state(kind: Kind) -> (Role, Option<Toggled>) {
    match kind {
        Kind::Button | Kind::DefaultButton => (Role::Button, None),
        Kind::Toggle(on) => (Role::Button, Some(Toggled::from(on))),
        Kind::Checkbox(Check::Off) => (Role::CheckBox, Some(Toggled::False)),
        Kind::Checkbox(Check::On) => (Role::CheckBox, Some(Toggled::True)),
        Kind::Checkbox(Check::Mixed) => (Role::CheckBox, Some(Toggled::Mixed)),
        Kind::Radio(picked) => (Role::RadioButton, Some(Toggled::from(picked))),
    }
}

pub fn describe(id: &Id, kind: Kind, name: &str, enabled: bool, area: Rectangle) -> A11yTree {
    let (role, toggled) = role_and_state(kind);
    let mut node = Node::new(role);
    node.set_label(name.to_string());
    node.set_bounds(Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    ));
    if let Some(toggled) = toggled {
        node.set_toggled(toggled);
    }
    if enabled {
        node.add_action(Action::Focus);
        node.add_action(Action::Click);
    } else {
        node.set_disabled();
    }
    A11yTree::node_with_child_tree(A11yNode::new(node, id.clone()), A11yTree::default())
}
