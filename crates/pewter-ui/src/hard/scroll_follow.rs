// When the Tab key moves to a control that is scrolled out of sight, the view
// follows it. scroll.rs calls this.
//
// It only reacts when the focused control changes. Otherwise scrolling away
// from a focused control with the wheel would snap straight back.

use iced::advanced::widget::{Id, Operation, operation::Focusable};
use iced::advanced::{Layout, Shell};
use iced::{Element, Rectangle, Renderer, Theme};

use super::State;

/// Finds where the control with the keyboard is, if it is under this view.
#[derive(Default)]
struct Find {
    at: Option<Rectangle>,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.at = Some(bounds);
        }
    }
}

/// How far to scroll so that `item` is inside `view`. Zero if it already is.
fn needed(item: Rectangle, view: Rectangle) -> f32 {
    if item.y < view.y {
        item.y - view.y
    } else {
        // Never so far that the top of a tall item leaves the view.
        (item.y + item.height - view.y - view.height)
            .max(0.0)
            .min(item.y - view.y)
    }
}

pub fn follow<Message>(
    state: &mut State,
    content: &mut Element<'_, Message, Theme, Renderer>,
    children: &mut [iced::advanced::widget::Tree],
    layout: Layout<'_>,
    renderer: &Renderer,
    shell: &mut Shell<'_, Message>,
) {
    let (Some(child), Some(spot)) = (children.first_mut(), layout.children().next()) else {
        return;
    };
    let mut found = Find::default();
    content
        .as_widget_mut()
        .operate(child, spot, renderer, &mut found);
    // Where it is within the content, which scrolling does not change.
    let place = found.at.map(|item| (item.x, item.y - spot.bounds().y));
    if place == state.followed {
        return;
    }
    state.followed = place;
    let Some(item) = found.at else {
        return;
    };
    let distance = needed(item, layout.bounds());
    if distance != 0.0 {
        state.offset = (state.offset + distance).round().max(0.0);
        shell.invalidate_layout();
        shell.request_redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: f32, height: f32) -> Rectangle {
        Rectangle {
            x: 0.0,
            y,
            width: 10.0,
            height,
        }
    }

    #[test]
    fn the_view_moves_only_as_far_as_it_has_to() {
        let view = at(100.0, 100.0);
        assert_eq!(needed(at(120.0, 20.0), view), 0.0);
        assert_eq!(needed(at(90.0, 20.0), view), -10.0);
        assert_eq!(needed(at(190.0, 20.0), view), 10.0);
        // Taller than the view: show its top.
        assert_eq!(needed(at(150.0, 300.0), view), 50.0);
    }
}
