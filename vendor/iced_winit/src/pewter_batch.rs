// Pewter patch. Events wait in a queue, and the toolkit used to give every one
// of them the mouse's newest position. When the program lagged, a press landed
// wherever the mouse had gone since, and a quick drag was missed.
//
// So a batch now ends just before the first mouse move that follows a button
// press or release. The rest is handled on the next turn, in order.

use std::collections::HashMap;

use crate::core::{self, Point, mouse, window};

#[derive(Default)]
pub struct Batch {
    clicked: bool,
    full: bool,
    moved: Option<Point>,
}

impl Batch {
    /// Whether this event belongs to the batch. Once one is refused, so are all
    /// that follow, so that nothing is handled out of order.
    pub fn takes(&mut self, event: &core::Event) -> bool {
        match event {
            core::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                self.full |= self.clicked;
                if !self.full {
                    self.moved = Some(*position);
                }
            }
            core::Event::Mouse(
                mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_),
            ) => self.clicked = true,
            _ => {}
        }
        !self.full
    }

    /// Whether events were left for the next turn.
    pub fn left_some(&self) -> bool {
        self.full
    }

    /// Where the mouse was while this batch happened.
    pub fn cursor(
        &self,
        moved_to: &mut HashMap<window::Id, Point>,
        id: window::Id,
        now: mouse::Cursor,
    ) -> mouse::Cursor {
        if let Some(point) = self.moved {
            let _ = moved_to.insert(id, point);
        }
        match (self.clicked, moved_to.get(&id)) {
            // Only a click needs the older position.
            (true, Some(point)) if now != mouse::Cursor::Unavailable => {
                mouse::Cursor::Available(*point)
            }
            _ => now,
        }
    }
}
