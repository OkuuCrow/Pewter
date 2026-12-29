// What the mouse, the wheel, the keyboard, and a screen reader do to a scroll
// view. Holding an arrow or the track keeps moving. scroll.rs calls this.

use std::time::{Duration, Instant};

use iced::advanced::{Layout, Shell};
use iced::keyboard::{self, key};
use iced::{Event, Point, mouse, window};
use iced_accessibility::accesskit::{Action, ActionData, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};

use super::{State, sizes};
use crate::hard::scroll_bar::{Bar, Part};

/// How far one press of an arrow, or one notch of the wheel, moves.
const LINE: f32 = 21.0;
const FIRST_REPEAT: Duration = Duration::from_millis(400);
const NEXT_REPEAT: Duration = Duration::from_millis(90);

/// Scrolls to `wanted`, or as near as the content allows.
fn go<Message>(state: &mut State, wanted: f32, layout: Layout<'_>, shell: &mut Shell<'_, Message>) {
    let offset = sizes(layout).keep_inside(wanted);
    if offset != state.offset {
        state.offset = offset;
        shell.invalidate_layout();
        shell.request_redraw();
    }
}

/// Moves once, the way pressing `part` does.
fn step<Message>(
    state: &mut State,
    part: Part,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let page = (sizes(layout).view - LINE).max(LINE);
    let distance = match part {
        Part::UpArrow => -LINE,
        Part::DownArrow => LINE,
        Part::PageUp => -page,
        Part::PageDown => page,
        Part::Thumb => return,
    };
    go(state, state.offset + distance, layout, shell);
}

fn press<Message>(
    state: &mut State,
    point: Point,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let bar = Bar::beside(layout.bounds());
    let sizes = sizes(layout);
    state.held = bar.part_at(point, sizes, state.offset);
    state.memory.focused = state.held.is_some();
    let Some(part) = state.held else {
        return;
    };
    if part == Part::Thumb {
        let top = sizes.thumb(state.offset).map_or(0.0, |thumb| thumb.top);
        state.grip = point.y - bar.track().y - top;
    } else {
        step(state, part, layout, shell);
        let first = Instant::now() + FIRST_REPEAT;
        state.repeat_at = Some(first);
        shell.request_redraw_at(first);
    }
    shell.capture_event();
    shell.request_redraw();
}

fn drag<Message>(
    state: &mut State,
    point: Point,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let top = point.y - Bar::beside(layout.bounds()).track().y - state.grip;
    let wanted = sizes(layout).offset_for(top);
    go(state, wanted, layout, shell);
    shell.capture_event();
}

/// Moves again if an arrow or the track has been held long enough. Paging
/// stops when the thumb arrives under the mouse.
fn repeat<Message>(
    state: &mut State,
    now: Instant,
    cursor: mouse::Cursor,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let (Some(part), Some(due)) = (state.held, state.repeat_at) else {
        return;
    };
    if now < due {
        shell.request_redraw_at(due);
        return;
    }
    let bar = Bar::beside(layout.bounds());
    let under = cursor
        .position()
        .and_then(|point| bar.part_at(point, sizes(layout), state.offset));
    if under == Some(part) {
        step(state, part, layout, shell);
    }
    let next = now + NEXT_REPEAT;
    state.repeat_at = Some(next);
    shell.request_redraw_at(next);
}

fn wheel<Message>(
    state: &mut State,
    delta: mouse::ScrollDelta,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let down = match delta {
        mouse::ScrollDelta::Lines { y, .. } => -y * LINE,
        mouse::ScrollDelta::Pixels { y, .. } => -y,
    };
    let before = state.offset;
    go(state, state.offset + down, layout, shell);
    // At either end, the wheel is left for whatever is outside us.
    if state.offset != before {
        shell.capture_event();
    }
}

fn key_press<Message>(
    state: &mut State,
    pressed: &keyboard::Key,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let keyboard::Key::Named(named) = pressed else {
        return;
    };
    let wanted = match named {
        key::Named::ArrowUp => state.offset - LINE,
        key::Named::ArrowDown => state.offset + LINE,
        key::Named::PageUp => state.offset - sizes(layout).view,
        key::Named::PageDown => state.offset + sizes(layout).view,
        key::Named::Home => 0.0,
        key::Named::End => sizes(layout).furthest(),
        _ => return,
    };
    go(state, wanted, layout, shell);
    shell.capture_event();
}

fn reader<Message>(
    state: &mut State,
    action: Action,
    data: Option<&ActionData>,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    let wanted = match (action, data) {
        (Action::Increment, _) => state.offset + LINE,
        (Action::Decrement, _) => state.offset - LINE,
        (Action::SetValue, Some(ActionData::NumericValue(value))) => *value as f32,
        _ => return,
    };
    go(state, wanted, layout, shell);
}

pub fn handle<Message>(
    state: &mut State,
    event: &Event,
    cursor: mouse::Cursor,
    layout: Layout<'_>,
    shell: &mut Shell<'_, Message>,
) {
    // The part under the mouse lights up.
    if matches!(event, Event::Mouse(_)) {
        shell.request_redraw();
    }
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
            state.memory.focused = false;
            if let Some(point) = cursor.position() {
                press(state, point, layout, shell);
            }
        }
        Event::Mouse(mouse::Event::CursorMoved { .. }) if state.held == Some(Part::Thumb) => {
            if let Some(point) = cursor.position() {
                drag(state, point, layout, shell);
            }
        }
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            state.held = None;
            state.repeat_at = None;
        }
        Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(layout.bounds()) => {
            wheel(state, *delta, layout, shell);
        }
        Event::Window(window::Event::RedrawRequested(now)) => {
            repeat(state, *now, cursor, layout, shell);
        }
        Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.memory.focused => {
            key_press(state, key, layout, shell);
        }
        Event::A11y(target, request) if request.action == Action::Focus => {
            state.memory.focused = *target == state.memory.id;
            shell.request_redraw();
        }
        Event::A11y(target, request) if *target == state.memory.id => {
            reader(state, request.action, request.data.as_ref(), layout, shell);
        }
        _ => {}
    }
}

/// What a screen reader is told: a scroll bar with a number.
pub fn describe(name: &str, state: &State, layout: Layout<'_>) -> A11yTree {
    let area = Bar::beside(layout.bounds()).area;
    let mut node = Node::new(Role::ScrollBar);
    node.set_label(name.to_string());
    node.set_bounds(Rect::new(
        f64::from(area.x),
        f64::from(area.y),
        f64::from(area.x + area.width),
        f64::from(area.y + area.height),
    ));
    node.set_numeric_value(f64::from(state.offset));
    node.set_min_numeric_value(0.0);
    node.set_max_numeric_value(f64::from(sizes(layout).furthest()));
    node.set_numeric_value_step(f64::from(LINE));
    node.add_action(Action::Focus);
    node.add_action(Action::SetValue);
    node.add_action(Action::Increment);
    node.add_action(Action::Decrement);
    let node = A11yNode::new(node, state.memory.id.clone());
    A11yTree::node_with_child_tree(node, A11yTree::default())
}
