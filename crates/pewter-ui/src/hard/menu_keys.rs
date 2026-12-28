// What the keyboard and a screen reader do to a menu, and what the screen
// reader is told about its rows. Shared by both kinds of menu owner.

use iced::Rectangle;
use iced::advanced::Shell;
use iced::advanced::widget::Id;
use iced::keyboard::{self, key};
use iced_accessibility::accesskit::{Action, Node, Rect, Role, Toggled};
use iced_accessibility::{A11yNode, A11yTree};

use super::memory::is_press_key;
use super::menu_list::MenuState;
use super::menu_math::{self as math, is_divider};

/// Handles a key while the menu is open.
pub fn key_press<Message>(
    menu: &mut MenuState,
    items: &[String],
    pressed: &keyboard::Key,
    on_pick: fn(usize) -> Message,
    shell: &mut Shell<'_, Message>,
) {
    match pressed {
        keyboard::Key::Named(key::Named::ArrowDown) => menu.lit = math::step(items, menu.lit, true),
        keyboard::Key::Named(key::Named::ArrowUp) => menu.lit = math::step(items, menu.lit, false),
        keyboard::Key::Named(key::Named::Home) => menu.lit = math::step(items, None, true),
        keyboard::Key::Named(key::Named::End) => menu.lit = math::step(items, None, false),
        keyboard::Key::Named(key::Named::Escape | key::Named::Tab) => menu.close(),
        other if is_press_key(other) => {
            if let Some(row) = menu.lit {
                shell.publish(on_pick(row));
            }
            menu.close();
        }
        _ => return,
    }
    shell.capture_event();
    shell.request_redraw();
}

/// A screen reader pressing one of the rows. Says whether `target` was one.
pub fn reader_press<Message>(
    menu: &mut MenuState,
    ids: &[Id],
    target: &Id,
    action: Action,
    on_pick: fn(usize) -> Message,
    shell: &mut Shell<'_, Message>,
) -> bool {
    let Some(row) = ids.iter().position(|id| id == target) else {
        return false;
    };
    if action == Action::Click && menu.anchor.is_some() {
        shell.publish(on_pick(row));
        menu.close();
        shell.request_redraw();
    }
    true
}

fn bounds(area: Rectangle) -> Rect {
    Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    )
}

/// The open menu and its rows, or nothing while it is closed.
pub fn describe(
    menu: &MenuState,
    menu_id: &Id,
    ids: &[Id],
    items: &[String],
    checked: Option<usize>,
) -> A11yTree {
    if menu.anchor.is_none() {
        return A11yTree::default();
    }
    let mut rows = Vec::new();
    for (index, (item, id)) in items.iter().zip(ids).enumerate() {
        if is_divider(item) {
            continue;
        }
        let (top, height) = math::row(items, index);
        let mut node = Node::new(Role::MenuItem);
        node.set_label(item.clone());
        node.set_bounds(bounds(Rectangle {
            y: menu.area.y + top,
            height,
            ..menu.area
        }));
        if checked == Some(index) {
            node.set_toggled(Toggled::True);
        }
        node.add_action(Action::Click);
        let node = A11yNode::new(node, id.clone());
        rows.push(A11yTree::node_with_child_tree(node, A11yTree::default()));
    }
    let mut node = Node::new(Role::Menu);
    node.set_bounds(bounds(menu.area));
    let node = A11yNode::new(node, menu_id.clone());
    A11yTree::node_with_child_tree(node, A11yTree::join(rows.into_iter()))
}
