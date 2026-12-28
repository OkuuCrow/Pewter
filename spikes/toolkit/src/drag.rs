// Drag and drop for the toolkit test: one widget that starts a drag holding some
// text, and one that accepts it. Both wrap another widget and pass it through.
// The approach follows libcosmic's dnd_source and dnd_destination widgets.

use std::borrow::Cow;

use iced::advanced::clipboard::{DndDestinationRectangles, DndSource};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::clipboard::dnd::{DndAction, DndDestinationRectangle, DndEvent, OfferEvent, Rectangle as DndRectangle};
use iced::clipboard::mime::AsMimeTypes;
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, mouse, window};

const TEXT_TYPE: &str = "text/plain;charset=utf-8";
/// How far the pointer must move before a press counts as a drag.
const DRAG_THRESHOLD: f32 = 5.0;
/// Any number that is different for each drop area on a screen.
const DROP_AREA_ID: u128 = 1;

struct DragText(String);

impl AsMimeTypes for DragText {
    fn available(&self) -> Cow<'static, [String]> {
        Cow::Owned(vec![TEXT_TYPE.to_string()])
    }

    fn as_bytes(&self, _mime_type: &str) -> Option<Cow<'static, [u8]>> {
        Some(Cow::Owned(self.0.clone().into_bytes()))
    }
}

pub struct DragBox<'a, Message> {
    content: Element<'a, Message>,
    /// The window and text a drag from this box starts with, if it is a source.
    drag_text: Option<(window::Id, String)>,
    /// What to send when text is dropped on this box, if it is a target.
    on_drop: Option<fn(String) -> Message>,
}

pub fn drag_source<'a, Message: 'a>(
    content: Element<'a, Message>,
    window: window::Id,
    drag_text: &str,
) -> Element<'a, Message> {
    Element::new(DragBox {
        content,
        drag_text: Some((window, drag_text.to_string())),
        on_drop: None,
    })
}

pub fn drop_target<'a, Message: 'a>(
    content: Element<'a, Message>,
    on_drop: fn(String) -> Message,
) -> Element<'a, Message> {
    Element::new(DragBox {
        content,
        drag_text: None,
        on_drop: Some(on_drop),
    })
}

#[derive(Default)]
struct State {
    pressed_at: Option<Point>,
}

impl<Message> DragBox<'_, Message> {
    fn handle_source(
        &self,
        state: &mut State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        clipboard: &mut dyn Clipboard,
    ) {
        let Some((window, drag_text)) = &self.drag_text else {
            return;
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.pressed_at = cursor.position_over(bounds);
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.pressed_at = None;
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let Some(start) = state.pressed_at else { return };
                if start.distance(*position) < DRAG_THRESHOLD {
                    return;
                }
                state.pressed_at = None;
                println!("EVENT drag-started");
                clipboard.start_dnd(
                    false,
                    // The fork needs the window the drag starts from.
                    Some(DndSource::Surface(*window)),
                    None,
                    Box::new(DragText(drag_text.clone())),
                    DndAction::Copy,
                );
            }
            _ => {}
        }
    }

    fn handle_target(&self, event: &Event, shell: &mut Shell<'_, Message>) {
        let Some(on_drop) = self.on_drop else { return };
        if let Event::Dnd(DndEvent::Offer(Some(DROP_AREA_ID), offer)) = event {
            if let OfferEvent::Data { data, .. } = offer {
                shell.publish(on_drop(String::from_utf8_lossy(data).into_owned()));
            }
            shell.capture_event();
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for DragBox<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        self.content.as_widget_mut().layout(child, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(child) = tree.children.first() {
            self.content
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        self.handle_source(state, event, layout.bounds(), cursor, clipboard);
        self.handle_target(event, shell);
    }

    fn drag_destinations(
        &self,
        _state: &Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        rectangles: &mut DndDestinationRectangles,
    ) {
        if self.on_drop.is_none() {
            return;
        }
        let bounds = layout.bounds();
        rectangles.push(DndDestinationRectangle {
            id: DROP_AREA_ID,
            rectangle: DndRectangle {
                x: f64::from(bounds.x),
                y: f64::from(bounds.y),
                width: f64::from(bounds.width),
                height: f64::from(bounds.height),
            },
            mime_types: vec![Cow::Borrowed(TEXT_TYPE)],
            actions: DndAction::Copy,
            preferred: DndAction::Copy,
        });
    }
}
