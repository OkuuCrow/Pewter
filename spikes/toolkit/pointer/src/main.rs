// A virtual mouse for test scripts. It reads commands from standard input, one
// per line: "move X Y", "down", "up",
// "rightdown", "rightup", "wait MILLISECONDS". It stays connected
// until input ends, so the test compositor keeps having a pointer.

use std::io::BufRead;
use std::thread::sleep;
use std::time::{Duration, Instant};

use wayland_client::protocol::{wl_pointer::{Axis, ButtonState}, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1 as Manager,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1 as Pointer,
};

/// The Linux input code for the left mouse button.
const LEFT_BUTTON: u32 = 0x110;
const RIGHT_BUTTON: u32 = 0x111;
/// The size of the test screen that "move" positions are measured against.
const SCREEN: (u32, u32) = (800, 600);

#[derive(Default)]
struct App {
    manager: Option<Manager>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for App {
    fn event(
        app: &mut App,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<App>,
    ) {
        if let wl_registry::Event::Global { name, interface, .. } = event
            && interface == "zwlr_virtual_pointer_manager_v1"
        {
            app.manager = Some(registry.bind(name, 1, queue, ()));
        }
    }
}

delegate_noop!(App: ignore Manager);
delegate_noop!(App: ignore Pointer);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connection = Connection::connect_to_env()?;
    let mut queue = connection.new_event_queue();
    let handle = queue.handle();
    connection.display().get_registry(&handle, ());
    let mut app = App::default();
    queue.roundtrip(&mut app)?;
    let manager = app.manager.as_ref().ok_or("this compositor has no virtual pointer")?;
    let pointer = manager.create_virtual_pointer(None, &handle, ());

    let started = Instant::now();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let words: Vec<&str> = line.split_whitespace().collect();
        let time = started.elapsed().as_millis() as u32;
        match words.as_slice() {
            ["move", x, y] => {
                pointer.motion_absolute(time, x.parse()?, y.parse()?, SCREEN.0, SCREEN.1)
            }
            ["down"] => pointer.button(time, LEFT_BUTTON, ButtonState::Pressed),
            ["up"] => pointer.button(time, LEFT_BUTTON, ButtonState::Released),
            ["rightdown"] => pointer.button(time, RIGHT_BUTTON, ButtonState::Pressed),
            ["rightup"] => pointer.button(time, RIGHT_BUTTON, ButtonState::Released),
            // Turns the wheel; positive numbers scroll down.
            ["wheel", notches] => {
                let notches: i32 = notches.parse()?;
                let distance = f64::from(notches) * 15.0;
                pointer.axis_discrete(time, Axis::VerticalScroll, distance, notches)
            }
            ["wait", milliseconds] => sleep(Duration::from_millis(milliseconds.parse()?)),
            _ => return Err(format!("unknown command: {line}").into()),
        }
        pointer.frame();
        queue.roundtrip(&mut app)?;
    }
    Ok(())
}
