// Sliders and steppers: both pick a number between two limits, so one widget
// does both. A slider is dragged along a track; a stepper is a pair of small
// arrows.
//
// The widget never stores the number. The app owns it, passes it in on every
// redraw, and gets a message when the user asks for a different one.
//
// Holding a stepper's arrow keeps counting: after a short wait, then steadily.
//
// Keyboard: arrows move one step, Home and End jump to the limits. Screen
// readers can read the number and set it. Drawing is in range_draw.rs and the
// arithmetic is in range_math.rs.

use std::time::{Duration, Instant};

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::keyboard::{self, key};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse, window};
use iced_accessibility::accesskit::{Action, ActionData, Node, Rect, Role};
use iced_accessibility::{A11yNode, A11yTree};
use pewter_theme::Look;

use super::memory::Memory;
use super::range_math::Limits;
use crate::direction::right_to_left;

#[path = "range_draw.rs"]
mod draw;

/// How long an arrow must be held before it starts repeating.
const FIRST_REPEAT: Duration = Duration::from_millis(400);
/// The time between repeats after that.
const NEXT_REPEAT: Duration = Duration::from_millis(90);

/// Which way the Right arrow goes: up when reading left to right.
fn forward() -> f32 {
    if right_to_left() { -1.0 } else { 1.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Slider,
    SliderWithTicks,
    Stepper,
}

pub struct Range<Message> {
    look: Look,
    style: Style,
    name: String,
    value: f32,
    limits: Limits,
    on_change: Option<fn(f32) -> Message>,
}

impl<Message> Range<Message> {
    pub fn new(look: &Look, style: Style, name: &str, value: f32, limits: Limits) -> Self {
        Range {
            look: look.clone(),
            style,
            name: name.to_string(),
            value: limits.snap(value),
            limits,
            on_change: None,
        }
    }

    /// Sets the message to send for a new number. Without this it is disabled.
    pub fn on_change(mut self, message: fn(f32) -> Message) -> Self {
        self.on_change = Some(message);
        self
    }

    /// Asks the app for `wanted`, unless that is what it already has.
    fn change(&self, wanted: f32, shell: &mut Shell<'_, Message>) {
        let Some(message) = self.on_change else {
            return;
        };
        let value = self.limits.snap(wanted);
        if value != self.value {
            shell.publish(message(value));
        }
        shell.capture_event();
    }

    fn press_at(&self, position: mouse::Cursor, area: Rectangle, shell: &mut Shell<'_, Message>) {
        let Some(point) = position.position() else {
            return;
        };
        if self.style == Style::Stepper {
            // The top half counts up and the bottom half counts down.
            let up = point.y < area.center_y();
            let step = if up {
                self.limits.step
            } else {
                -self.limits.step
            };
            self.change(self.value + step, shell);
        } else {
            // Measure from the side the slider starts on.
            let across = if right_to_left() {
                area.x + area.x + area.width - point.x
            } else {
                point.x
            };
            let value = self.limits.value_at(across, area.x, area.width);
            self.change(value, shell);
        }
    }

    fn handle_mouse(
        &self,
        memory: &mut Memory,
        event: &mouse::Event,
        cursor: mouse::Cursor,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                memory.focused = false;
                memory.held = cursor.is_over(area) && self.on_change.is_some();
                if memory.held {
                    self.press_at(cursor, area, shell);
                }
                if memory.held && self.style == Style::Stepper {
                    let first = Instant::now() + FIRST_REPEAT;
                    memory.repeat_at = Some(first);
                    shell.request_redraw_at(first);
                }
            }
            // Dragging keeps working after the mouse leaves the slider.
            mouse::Event::CursorMoved { .. } if memory.held && self.style != Style::Stepper => {
                self.press_at(cursor, area, shell);
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                memory.held = false;
                memory.repeat_at = None;
            }
            _ => {}
        }
        shell.request_redraw();
    }

    /// Counts again if a stepper's arrow has been held long enough.
    fn repeat(
        &self,
        memory: &mut Memory,
        now: Instant,
        cursor: mouse::Cursor,
        area: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(due) = memory.repeat_at else {
            return;
        };
        // Sliding off the arrow pauses the count.
        if now < due {
            shell.request_redraw_at(due);
            return;
        }
        if cursor.is_over(area) {
            self.press_at(cursor, area, shell);
        }
        let next = now + NEXT_REPEAT;
        memory.repeat_at = Some(next);
        shell.request_redraw_at(next);
    }

    fn handle_key(&self, pressed: &keyboard::Key, shell: &mut Shell<'_, Message>) {
        let keyboard::Key::Named(named) = pressed else {
            return;
        };
        let wanted = match named {
            key::Named::ArrowUp => self.value + self.limits.step,
            key::Named::ArrowDown => self.value - self.limits.step,
            key::Named::ArrowRight => self.value + self.limits.step * forward(),
            key::Named::ArrowLeft => self.value - self.limits.step * forward(),
            key::Named::Home => self.limits.min,
            key::Named::End => self.limits.max,
            _ => return,
        };
        self.change(wanted, shell);
    }

    /// A screen reader asking for a different number.
    fn handle_reader(
        &self,
        action: Action,
        data: Option<&ActionData>,
        shell: &mut Shell<'_, Message>,
    ) {
        let wanted = match (action, data) {
            (Action::Increment, _) => self.value + self.limits.step,
            (Action::Decrement, _) => self.value - self.limits.step,
            (Action::SetValue, Some(ActionData::NumericValue(value))) => *value as f32,
            _ => return,
        };
        self.change(wanted, shell);
    }

    fn describe(&self, area: Rectangle) -> Node {
        let role = match self.style {
            Style::Stepper => Role::SpinButton,
            Style::Slider | Style::SliderWithTicks => Role::Slider,
        };
        let mut node = Node::new(role);
        node.set_label(self.name.clone());
        node.set_bounds(Rect::new(
            f64::from(area.x),
            f64::from(area.y),
            f64::from(area.x + area.width),
            f64::from(area.y + area.height),
        ));
        node.set_numeric_value(f64::from(self.value));
        node.set_min_numeric_value(f64::from(self.limits.min));
        node.set_max_numeric_value(f64::from(self.limits.max));
        node.set_numeric_value_step(f64::from(self.limits.step));
        if self.on_change.is_some() {
            node.add_action(Action::Focus);
            node.add_action(Action::SetValue);
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        } else {
            node.set_disabled();
        }
        node
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Range<Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Memory>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Memory::new())
    }

    fn size(&self) -> Size<Length> {
        let size = draw::size(self.style);
        Size::new(Length::Fixed(size.width), Length::Fixed(size.height))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(draw::size(self.style))
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_change.is_some() {
            let memory = tree.state.downcast_mut::<Memory>();
            let id = memory.id.clone();
            operation.focusable(Some(&id), layout.bounds(), memory);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let memory = tree.state.downcast_mut::<Memory>();
        match event {
            Event::Mouse(mouse_event) => {
                self.handle_mouse(memory, mouse_event, cursor, layout.bounds(), shell);
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                self.repeat(memory, *now, cursor, layout.bounds(), shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if memory.focused => {
                self.handle_key(key, shell);
            }
            // A screen reader moving keyboard focus, here or somewhere else.
            Event::A11y(target, request) if request.action == Action::Focus => {
                memory.focused = *target == memory.id && self.on_change.is_some();
                shell.request_redraw();
            }
            Event::A11y(target, request) if *target == memory.id => {
                self.handle_reader(request.action, request.data.as_ref(), shell);
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.on_change.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
    ) {
        let shown = draw::Shown {
            fraction: self.limits.fraction(self.value),
            ticks: match self.style {
                Style::SliderWithTicks => self.limits.step_count(),
                _ => 0,
            },
            focused: tree.state.downcast_ref::<Memory>().focused,
            enabled: self.on_change.is_some(),
            pointer: cursor.position(),
            held: tree.state.downcast_ref::<Memory>().held,
        };
        if self.style == Style::Stepper {
            draw::stepper(renderer, &self.look, shown, layout.bounds());
        } else {
            draw::slider(renderer, &self.look, shown, layout.bounds());
        }
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let id = tree.state.downcast_ref::<Memory>().id.clone();
        let node = self.describe(layout.bounds());
        A11yTree::node_with_child_tree(A11yNode::new(node, id), A11yTree::default())
    }
}

impl<'a, Message: 'a> From<Range<Message>> for Element<'a, Message> {
    fn from(control: Range<Message>) -> Self {
        Element::new(control)
    }
}
