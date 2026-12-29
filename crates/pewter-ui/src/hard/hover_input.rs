// What the mouse, keyboard, and screen reader do to the wrapper in hover.rs,
// and what the screen reader is told about it.

use std::time::{Duration, Instant};

use iced::advanced::Shell;
use iced::advanced::widget::Id;
use iced::keyboard::{self, key};
use iced::{Event, Point, Rectangle, Size, mouse, window};
use iced_accessibility::accesskit::{Action, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};

use super::{Extra, State};
use crate::hard::menu_keys as keys;
use crate::hard::menu_math as math;

/// How long the mouse must rest before the tooltip appears.
const REST: Duration = Duration::from_millis(600);

pub fn handle<Message>(
    state: &mut State,
    extra: &Extra<Message>,
    event: &Event,
    cursor: mouse::Cursor,
    area: Rectangle,
    shell: &mut Shell<'_, Message>,
) {
    match extra {
        Extra::Mirrored => {}
        Extra::Tooltip(_) => tooltip(state, event, cursor, area, shell),
        Extra::ContextMenu { items, on_pick } => {
            context(state, items, *on_pick, event, cursor, area, shell);
        }
    }
}

fn tooltip<Message>(
    state: &mut State,
    event: &Event,
    cursor: mouse::Cursor,
    area: Rectangle,
    shell: &mut Shell<'_, Message>,
) {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { .. }) => {
            if !cursor.is_over(area) {
                hide(state, shell);
            } else if state.bubble_at.is_none() {
                let due = Instant::now() + REST;
                state.show_at = Some(due);
                shell.request_redraw_at(due);
            }
        }
        Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::CursorLeft) => {
            hide(state, shell);
        }
        Event::Window(window::Event::RedrawRequested(now)) => {
            let Some(due) = state.show_at else {
                return;
            };
            if *now < due {
                shell.request_redraw_at(due);
                return;
            }
            state.show_at = None;
            state.bubble_at = cursor.position();
            shell.invalidate_layout();
            shell.request_redraw();
        }
        _ => {}
    }
}

/// Shows the note when the Tab key arrives at the control, and takes it away
/// when the keyboard moves on.
pub fn keyboard_tooltip<Message>(
    state: &mut State,
    focused: bool,
    area: Rectangle,
    shell: &mut Shell<'_, Message>,
) {
    if focused == state.had_keyboard {
        return;
    }
    state.had_keyboard = focused;
    if focused {
        // Just under the control, the way it sits under the mouse.
        state.bubble_at = Some(Point::new(area.center_x(), area.y + area.height - 16.0));
        shell.invalidate_layout();
        shell.request_redraw();
    } else {
        hide(state, shell);
    }
}

fn hide<Message>(state: &mut State, shell: &mut Shell<'_, Message>) {
    state.show_at = None;
    if state.bubble_at.take().is_some() {
        shell.request_redraw();
    }
}

fn open<Message>(state: &mut State, at: Point, shell: &mut Shell<'_, Message>) {
    state.menu.open(Rectangle::new(at, Size::ZERO), None);
    state.memory.focused = true;
    shell.capture_event();
    shell.request_redraw();
}

fn context<Message>(
    state: &mut State,
    items: &[String],
    on_pick: fn(usize) -> Message,
    event: &Event,
    cursor: mouse::Cursor,
    area: Rectangle,
    shell: &mut Shell<'_, Message>,
) {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(button)) => {
            let over = cursor.is_over(area);
            state.memory.focused = over;
            if *button == mouse::Button::Right
                && over
                && let Some(point) = cursor.position()
            {
                open(state, point, shell);
            }
        }
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
            if state.memory.focused =>
        {
            let menu_key = *key == keyboard::Key::Named(key::Named::ContextMenu)
                || (modifiers.shift() && *key == keyboard::Key::Named(key::Named::F10));
            if state.menu.anchor.is_some() {
                keys::key_press(&mut state.menu, items, key, on_pick, shell);
            } else if menu_key {
                open(state, area.position(), shell);
                state.menu.lit = math::step(items, None, true);
            }
        }
        Event::A11y(target, request) => {
            reader(state, target, request.action, on_pick, area, shell);
        }
        _ => {}
    }
}

fn reader<Message>(
    state: &mut State,
    target: &Id,
    action: Action,
    on_pick: fn(usize) -> Message,
    area: Rectangle,
    shell: &mut Shell<'_, Message>,
) {
    let State {
        memory, menu, rows, ..
    } = state;
    if keys::reader_press(menu, rows, target, action, on_pick, shell) {
        return;
    }
    match action {
        Action::Focus => memory.focused = *target == memory.id,
        Action::ShowContextMenu if *target == memory.id => open(state, area.position(), shell),
        _ => return,
    }
    shell.request_redraw();
}

fn bounds(area: Rectangle) -> Rect {
    Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    )
}

/// Adds what the wrapper knows to what the control inside reports.
pub fn describe<Message>(
    state: &State,
    extra: &Extra<Message>,
    inside: A11yTree,
    area: Rectangle,
) -> A11yTree {
    match extra {
        Extra::Mirrored => inside,
        Extra::Tooltip(words) => {
            if state.bubble_at.is_none() {
                return inside;
            }
            let mut node = Node::new(Role::Tooltip);
            node.set_label(words.clone());
            node.set_bounds(bounds(area));
            let tip = A11yNode::new(node, state.menu_id.clone());
            let tip = A11yTree::node_with_child_tree(tip, A11yTree::default());
            A11yTree::join([inside, tip].into_iter())
        }
        Extra::ContextMenu { items, .. } => {
            let mut node = Node::new(Role::Group);
            node.set_label("Has a menu");
            node.set_bounds(bounds(area));
            node.add_action(Action::Focus);
            node.add_action(Action::ShowContextMenu);
            let node = A11yNode::new(node, state.memory.id.clone());
            let menu = keys::describe(&state.menu, &state.menu_id, &state.rows, items, None);
            let both = A11yTree::join([inside, menu].into_iter());
            A11yTree::node_with_child_tree(node, both)
        }
    }
}
