# How the tests use the gallery and read what happened: the virtual mouse, the
# keyboard, and the accessibility tree that a screen reader sees.

import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

# Must match the output size in run.sh.
SCREEN = (1200, 1040)
# The virtual mouse measures positions against a screen of this size.
MOUSE_SCREEN = (800, 600)

mouse = subprocess.Popen([sys.argv[1]], stdin=subprocess.PIPE, text=True)
failures = []

def pause():
    time.sleep(0.6)


def settles(condition, seconds=10):
    """Waits for something to become true. Slow machines need longer."""
    deadline = time.time() + seconds
    while time.time() < deadline:
        try:
            if condition():
                return True
        except LookupError:
            pass
        time.sleep(0.2)
    return False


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
    # A control can vanish while we are walking, for example when a menu closes.
    if node is None:
        return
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


def contents(node):
    node.clear_cache_single()
    text = node.get_text_iface()
    return Atspi.Text.get_text(text, 0, -1)


def menu_rows():
    return [node.get_name() for node in walk(Atspi.get_desktop(0))
            if node.get_role_name() == "menu item"]


def chosen(name, role="list item"):
    return has(find(name, role), Atspi.StateType.SELECTED)


def has_item(name):
    try:
        find(name, "tree item")
    except LookupError:
        return False
    return True


def presses_so_far():
    """The number in the second page's status line."""
    for node in walk(Atspi.get_desktop(0)):
        if node.get_role_name() == "status bar":
            return int(node.get_name().split()[0])
    raise LookupError("no status line")


def looks(area):
    """The pixels of one part of the screen, to see whether it changed."""
    spot = "%d,%d %dx%d" % (area.x, area.y, area.width, area.height)
    return subprocess.run(["grim", "-t", "ppm", "-g", spot, "-"],
                          check=True, capture_output=True).stdout


def same(one, other):
    """Whether two pictures look alike. Redrawing part of a smoothed corner can
    change it by a shade or two, which nobody can see."""
    return len(one) == len(other) and all(abs(a - b) <= 3 for a, b in zip(one, other))


def lights_up(name, node, across=0.5, down=0.5):
    """Checks that a control looks different while the mouse is on it."""
    send_mouse(move_to(600, 1000))
    area = box(node)
    before = looks(area)
    send_mouse(move_to(area.x + area.width * across, area.y + area.height * down))
    check("mouse: %s lights up under the mouse" % name,
          settles(lambda: not same(looks(area), before)))
    send_mouse(move_to(600, 1000))
    check("mouse: %s goes back when the mouse leaves" % name,
          settles(lambda: same(looks(area), before)))
