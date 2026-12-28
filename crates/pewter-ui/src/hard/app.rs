// Opens one window and runs it. This wraps the toolkit's "application" so that
// apps only need two plain functions: one that handles a message and one that
// describes the window.
//
// It also loads Pewter's fonts and makes Tab and Shift+Tab move the keyboard
// focus, which the toolkit does not do by itself.

use iced::keyboard::{self, key};
use iced::widget::operation;
use iced::{Element, Size, Subscription, Task};

use crate::fonts;

/// What can happen: a message of the app's own, or a focus key.
#[derive(Debug, Clone)]
enum Event<Message> {
    App(Message),
    FocusNext,
    FocusPrevious,
}

fn focus_key<Message>(event: keyboard::Event) -> Option<Event<Message>> {
    let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };
    if key != keyboard::Key::Named(key::Named::Tab) {
        return None;
    }
    if modifiers.shift() {
        Some(Event::FocusPrevious)
    } else {
        Some(Event::FocusNext)
    }
}

fn listen_for_focus_keys<Message: Send + 'static, State>(
    _state: &State,
) -> Subscription<Event<Message>> {
    keyboard::listen().filter_map(focus_key)
}

/// The app's own state together with its two functions. The toolkit keeps one
/// of these, which lets `handle` and `show` below be ordinary functions.
struct App<State, Message> {
    state: State,
    update: fn(&mut State, Message),
    view: fn(&State) -> Element<'_, Message>,
}

fn handle<State, Message>(
    app: &mut App<State, Message>,
    event: Event<Message>,
) -> Task<Event<Message>>
where
    Message: Send + 'static,
{
    match event {
        Event::App(message) => {
            (app.update)(&mut app.state, message);
            Task::none()
        }
        Event::FocusNext => operation::focus_next(),
        Event::FocusPrevious => operation::focus_previous(),
    }
}

fn show<State, Message: 'static>(app: &App<State, Message>) -> Element<'_, Event<Message>> {
    (app.view)(&app.state).map(Event::App)
}

/// Runs a window until it is closed.
pub fn run<State, Message>(
    start: fn() -> State,
    update: fn(&mut State, Message),
    view: fn(&State) -> Element<'_, Message>,
    width: f32,
    height: f32,
) -> Result<(), String>
where
    State: 'static,
    Message: Clone + std::fmt::Debug + Send + 'static,
{
    let boot = move || {
        let app = App {
            state: start(),
            update,
            view,
        };
        (app, Task::none())
    };
    let mut application = iced::application(boot, handle, show)
        .subscription(listen_for_focus_keys)
        .window_size(Size::new(width, height));
    for file in fonts::FILES {
        application = application.font(file);
    }
    application.run().map_err(|error| error.to_string())
}
