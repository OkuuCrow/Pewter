// Toolkit test for docs/decisions/0001-toolkit.md. It opens a layer-shell bar
// with a popup menu and a named button, plus two windows to drag text between.
// Every interesting event is printed so a script (run.sh) can check it.

mod drag;

use cctk::sctk::reexports::protocols::xdg::shell::client::xdg_positioner::{Anchor, Gravity};
use iced::platform_specific::runtime::wayland::layer_surface::SctkLayerSurfaceSettings;
use iced::platform_specific::runtime::wayland::popup::{SctkPopupSettings, SctkPositioner};
use iced::platform_specific::shell::commands::layer_surface::{self, KeyboardInteractivity};
use iced::platform_specific::shell::commands::popup::get_popup;
use iced::widget::{button, column, container, row, text, text_input};
use iced::{Element, Length, Rectangle, Size, Task, window};

const BAR_HEIGHT: u32 = 25;

struct Spike {
    bar: window::Id,
    /// Kept for the whole run so a screen reader's "press" finds the button.
    menu_button: iced::widget::Id,
    popup: window::Id,
    source: window::Id,
    target: window::Id,
    typed: String,
    dropped: String,
}

#[derive(Debug, Clone)]
enum Message {
    OpenMenu,
    MenuChosen,
    Typed(String),
    Dropped(String),
    Opened,
}

fn boot() -> (Spike, Task<Message>) {
    let bar = window::Id::unique();
    let bar_settings = SctkLayerSurfaceSettings {
        id: bar,
        namespace: "pewter-spike-bar".to_string(),
        anchor: layer_surface::Anchor::TOP
            | layer_surface::Anchor::LEFT
            | layer_surface::Anchor::RIGHT,
        size: Some((None, Some(BAR_HEIGHT))),
        exclusive_zone: BAR_HEIGHT as i32,
        keyboard_interactivity: KeyboardInteractivity::OnDemand,
        ..SctkLayerSurfaceSettings::default()
    };
    let window_settings = window::Settings {
        size: Size::new(400.0, 200.0),
        ..window::Settings::default()
    };
    let (source, open_source) = window::open(window_settings.clone());
    let (target, open_target) = window::open(window_settings);
    let spike = Spike {
        bar,
        menu_button: iced::widget::Id::unique(),
        popup: window::Id::unique(),
        source,
        target,
        typed: String::new(),
        dropped: "nothing yet".to_string(),
    };
    let tasks = Task::batch([
        layer_surface::get_layer_surface(bar_settings),
        open_source.map(|_| Message::Opened),
        open_target.map(|_| Message::Opened),
    ]);
    (spike, tasks)
}

fn open_menu(spike: &mut Spike) -> Task<Message> {
    spike.popup = window::Id::unique();
    get_popup(SctkPopupSettings {
        parent: spike.bar,
        id: spike.popup,
        positioner: SctkPositioner {
            size: Some((160, 40)),
            anchor_rect: Rectangle {
                x: 0,
                y: 0,
                width: 100,
                height: BAR_HEIGHT as i32,
            },
            anchor: Anchor::BottomLeft,
            gravity: Gravity::BottomRight,
            ..SctkPositioner::default()
        },
        parent_size: None,
        grab: true,
        close_with_children: false,
        input_zone: None,
    })
}

fn update(spike: &mut Spike, message: Message) -> Task<Message> {
    match message {
        Message::OpenMenu => {
            println!("EVENT menu-opened");
            return open_menu(spike);
        }
        Message::MenuChosen => println!("EVENT menu-item-chosen"),
        Message::Typed(value) => {
            println!("EVENT typed [{value}]");
            spike.typed = value;
        }
        Message::Dropped(value) => {
            println!("EVENT dropped [{value}]");
            spike.dropped = value;
        }
        Message::Opened => println!("EVENT window-opened"),
    }
    Task::none()
}

fn view(spike: &Spike, id: window::Id) -> Element<'_, Message> {
    if id == spike.bar {
        let menu_button = button(text("Open menu"))
            .name("Open menu")
            .id(spike.menu_button.clone())
            .padding(2)
            .on_press(Message::OpenMenu);
        let field = text_input("type here", &spike.typed)
            .on_input(Message::Typed)
            .padding(2)
            .width(200);
        return row![menu_button, field].spacing(8).into();
    }
    if id == spike.popup {
        let item = button(text("A menu item"))
            .name("A menu item")
            .width(Length::Fill)
            .on_press(Message::MenuChosen);
        return container(item).padding(4).into();
    }
    if id == spike.source {
        let label = container(text("Drag me to the other window")).padding(40);
        return column![drag::drag_source(label.into(), id, "hello from the source window")].into();
    }
    if id == spike.target {
        let words = text(format!("Dropped here: {}", spike.dropped));
        let area = container(words).width(Length::Fill).height(Length::Fill);
        return drag::drop_target(area.into(), Message::Dropped);
    }
    text("").into()
}

fn title(spike: &Spike, id: window::Id) -> String {
    if id == spike.source {
        "source".to_string()
    } else if id == spike.target {
        "target".to_string()
    } else {
        "spike".to_string()
    }
}

fn main() -> iced::Result {
    iced::daemon(boot, update, view).title(title).run()
}
