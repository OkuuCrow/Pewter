# Uses the gallery the way a person would (mouse, keyboard, screen reader) and
# checks what happens. Results are read from the accessibility tree, which is
# what a screen reader sees. run.sh starts this inside a headless Sway.
#
# Only the first look (Pewter) is exercised: all four share the same code.

import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

# Must match the output size in run.sh.
SCREEN = (1200, 760)
# The virtual mouse measures positions against a screen of this size.
MOUSE_SCREEN = (800, 600)

mouse = subprocess.Popen([sys.argv[1]], stdin=subprocess.PIPE, text=True)
failures = []


def pause():
    time.sleep(0.6)


def send_mouse(*commands):
    for command in commands:
        mouse.stdin.write(command + "\nwait 80\n")
    mouse.stdin.flush()
    pause()


def move_to(x, y):
    return "move %d %d" % (x * MOUSE_SCREEN[0] / SCREEN[0], y * MOUSE_SCREEN[1] / SCREEN[1])


def key(name):
    subprocess.run(["wtype", "-s", "200", "-k", name], check=True)
    pause()


def walk(node):
    yield node
    for index in range(node.get_child_count()):
        yield from walk(node.get_child_at_index(index))


def find(name, role):
    """The first control with this name, which is the Pewter one."""
    for node in walk(Atspi.get_desktop(0)):
        node.clear_cache_single()
        if node.get_name() == name and node.get_role_name() == role:
            return node
    raise LookupError("no %s called %s" % (role, name))


def has(node, state):
    node.clear_cache_single()
    return node.get_state_set().contains(state)


def box(node):
    return node.get_component_iface().get_extents(Atspi.CoordType.WINDOW)


def click(node, across=0.5, down=0.5):
    area = box(node)
    spot = move_to(area.x + area.width * across, area.y + area.height * down)
    send_mouse(spot, "down", "up")


def value(node):
    node.clear_cache_single()
    return round(node.get_value_iface().get_current_value())


def check(what, passed):
    print(("PASS  " if passed else "FAIL  ") + what)
    if not passed:
        failures.append(what)


def check_checkbox():
    mark = find("Click me", "check box")
    before = has(mark, Atspi.StateType.CHECKED)
    click(mark)
    check("mouse: a click toggles a checkbox", has(mark, Atspi.StateType.CHECKED) != before)

    before = has(mark, Atspi.StateType.CHECKED)
    area = box(mark)
    send_mouse(move_to(area.x + 5, area.y + 5), "down", move_to(600, 750), "up")
    check("mouse: dragging off cancels the click", has(mark, Atspi.StateType.CHECKED) == before)

    mark.get_action_iface().do_action(0)
    pause()
    check("reader: pressing a checkbox works", has(mark, Atspi.StateType.CHECKED) != before)


def check_slider():
    slider = find("Volume", "slider")
    area = box(slider)
    middle = area.y + area.height / 2
    send_mouse(move_to(area.x + 5, middle), "down", move_to(area.x + area.width + 40, middle), "up")
    check("mouse: dragging a slider past its end gives the maximum", value(slider) == 100)

    slider.get_value_iface().set_current_value(30)
    pause()
    check("reader: setting a slider works", value(slider) == 30)

    slider.get_component_iface().grab_focus()
    pause()
    check("reader: focus can be moved to a slider", has(slider, Atspi.StateType.FOCUSED))
    key("Right")
    check("keyboard: Right adds one step", value(slider) == 40)
    key("End")
    check("keyboard: End goes to the maximum", value(slider) == 100)
    key("Home")
    check("keyboard: Home goes to the minimum", value(slider) == 0)

    locked = find("Locked", "slider")
    click(locked, across=0.9)
    check("a disabled slider ignores the mouse", value(locked) == 30)


def check_stepper():
    stepper = find("Volume steps", "spin button")
    start = value(stepper)
    click(stepper, down=0.25)
    check("mouse: the top arrow counts up", value(stepper) == start + 10)
    click(stepper, down=0.75)
    check("mouse: the bottom arrow counts down", value(stepper) == start)


def check_tabs_and_triangle():
    fonts = find("Fonts", "page tab")
    click(fonts)
    check("mouse: a click picks a tab", has(fonts, Atspi.StateType.SELECTED))

    triangle = find("More details", "toggle button")
    triangle.get_component_iface().grab_focus()
    pause()
    key("Return")
    triangle = find("More details", "toggle button")
    check("keyboard: Enter opens a triangle", has(triangle, Atspi.StateType.PRESSED))


def check_tab_key():
    key("Tab")
    focused = []
    for node in walk(Atspi.get_desktop(0)):
        if has(node, Atspi.StateType.FOCUSED) and node.get_role_name() != "frame":
            focused.append(node.get_name())
    print("      focus after Tab:", focused)
    check("keyboard: after Tab the reader is told what has focus", len(focused) == 1)


def check_group():
    group = find("Sound", "panel")
    names = [node.get_name() for node in walk(group)]
    check("reader: a group box contains its controls", "Volume" in names)


for test in (check_checkbox, check_slider, check_stepper, check_tabs_and_triangle,
             check_tab_key, check_group):
    try:
        test()
    except Exception as error:
        check("%s stopped: %r" % (test.__name__, error), False)

mouse.stdin.close()
sys.exit(1 if failures else 0)
