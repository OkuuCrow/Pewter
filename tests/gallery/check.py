# Uses the gallery the way a person would (mouse, keyboard, screen reader) and
# checks what happens. Results are read from the accessibility tree, which is
# what a screen reader sees. run.sh starts this inside a headless Sway.
#
# Only the first look (Pewter) is exercised: all four share the same code.

import os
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


def check_disabled():
    button = find("Disabled", "button")
    check("reader: a disabled button is reported as disabled",
          not has(button, Atspi.StateType.ENABLED))


def check_label():
    words = [node.get_name() for node in walk(Atspi.get_desktop(0))
             if node.get_role_name() == "label"]
    check("reader: plain text can be read", "Pressed 0 times" in words)


def check_checkbox():
    mark = find("Click me", "check box")

    def checked():
        return has(mark, Atspi.StateType.CHECKED)

    before = checked()
    click(mark)
    check("mouse: a click toggles a checkbox", settles(lambda: checked() != before))

    before = checked()
    area = box(mark)
    send_mouse(move_to(area.x + 5, area.y + 5), "down", move_to(600, 750), "up")
    time.sleep(2)
    check("mouse: dragging off cancels the click", checked() == before)

    mark.get_action_iface().do_action(0)
    check("reader: pressing a checkbox works", settles(lambda: checked() != before))


def check_slider():
    slider = find("Volume", "slider")
    area = box(slider)
    middle = area.y + area.height / 2
    send_mouse(move_to(area.x + 5, middle), "down")
    # Wait until the press has registered before moving. The toolkit gives a
    # late press the mouse's newest position (see "Known bugs" in docs/PLAN.md).
    check("mouse: pressing the left end of a slider gives the minimum",
          settles(lambda: value(slider) == 0))
    send_mouse(move_to(area.x + area.width + 40, middle))
    check("mouse: dragging past the end gives the maximum",
          settles(lambda: value(slider) == 100))
    send_mouse("up")

    slider.get_value_iface().set_current_value(30)
    check("reader: setting a slider works", settles(lambda: value(slider) == 30))

    slider.get_component_iface().grab_focus()
    check("reader: focus can be moved to a slider",
          settles(lambda: has(slider, Atspi.StateType.FOCUSED)))
    key("Right")
    check("keyboard: Right adds one step", settles(lambda: value(slider) == 40))
    key("End")
    check("keyboard: End goes to the maximum", settles(lambda: value(slider) == 100))
    key("Home")
    check("keyboard: Home goes to the minimum", settles(lambda: value(slider) == 0))

    locked = find("Locked", "slider")
    click(locked, across=0.9)
    time.sleep(2)
    check("a disabled slider ignores the mouse", value(locked) == 30)


def check_stepper():
    stepper = find("Volume steps", "spin button")
    start = value(stepper)
    click(stepper, down=0.25)
    check("mouse: the top arrow counts up", settles(lambda: value(stepper) == start + 10))
    click(stepper, down=0.75)
    check("mouse: the bottom arrow counts down", settles(lambda: value(stepper) == start))

    area = box(stepper)
    send_mouse(move_to(area.x + area.width / 2, area.y + area.height * 0.25), "down")
    check("mouse: holding an arrow keeps counting",
          settles(lambda: value(stepper) >= min(start + 30, 100)))
    send_mouse("up")
    stopped = value(stepper)
    time.sleep(1.5)
    check("mouse: letting go stops the count", value(stepper) == stopped)


def check_tab_arrows():
    def picked(name):
        return has(find(name, "page tab"), Atspi.StateType.SELECTED)

    find("Looks", "page tab").get_component_iface().grab_focus()
    pause()
    key("Right")
    check("keyboard: Right picks the next tab", settles(lambda: picked("Fonts")))
    key("Right")
    check("keyboard: and again picks the one after", settles(lambda: picked("Sounds")))
    key("Left")
    check("keyboard: Left goes back", settles(lambda: picked("Fonts")))


def check_tabs_and_triangle():
    fonts = find("Fonts", "page tab")
    click(fonts)
    check("mouse: a click picks a tab",
          settles(lambda: has(fonts, Atspi.StateType.SELECTED)))

    triangle = find("More details", "toggle button")
    triangle.get_component_iface().grab_focus()
    pause()
    key("Return")
    check("keyboard: Enter opens a triangle",
          settles(lambda: has(find("More details", "toggle button"), Atspi.StateType.PRESSED)))


def contents(node):
    node.clear_cache_single()
    text = node.get_text_iface()
    return Atspi.Text.get_text(text, 0, -1)


def check_text_fields():
    name = find("Name", "entry")
    click(name)
    check("mouse: clicking a text field focuses it",
          settles(lambda: has(name, Atspi.StateType.FOCUSED)))
    subprocess.run(["wtype", "-s", "300", "héllo"], check=True)
    check("keyboard: typing fills the field", settles(lambda: contents(name) == "héllo"))
    check("reader: the caret is reported at the end",
          settles(lambda: Atspi.Text.get_caret_offset(name.get_text_iface()) == 5))
    key("BackSpace")
    check("keyboard: Backspace deletes a character", settles(lambda: contents(name) == "héll"))
    secret = find("Password", "password text")
    check("reader: a password is only ever dots", settles(lambda: contents(secret) == "••••"))


def check_list():
    games = find("Games", "list item")
    click(games)
    check("mouse: a click picks a row", settles(lambda: has(games, Atspi.StateType.SELECTED)))
    key("Down")
    check("keyboard: Down picks the next row",
          settles(lambda: has(find("Orange Stick", "list item"), Atspi.StateType.SELECTED)))
    key("Home")
    check("keyboard: Home picks the first row",
          settles(lambda: has(find("Main Drive", "list item"), Atspi.StateType.SELECTED)))
    games.get_action_iface().do_action(0)
    check("reader: a row can be picked", settles(lambda: has(games, Atspi.StateType.SELECTED)))


def focused_names():
    names = []
    for node in walk(Atspi.get_desktop(0)):
        if has(node, Atspi.StateType.FOCUSED) and node.get_role_name() != "frame":
            names.append(node.get_name())
    return names


def check_tab_key():
    key("Tab")
    check("keyboard: after Tab the reader is told what has focus",
          settles(lambda: len(focused_names()) == 1))


def check_group():
    group = find("Sound", "panel")
    names = [node.get_name() for node in walk(group)]
    check("reader: a group box contains its controls", "Volume" in names)


def check_scroll():
    bar = find("Lines", "scroll bar")
    area = box(bar)
    arrow = 8 / area.height
    click(bar, down=1 - arrow)
    check("mouse: the bottom arrow scrolls one line", settles(lambda: value(bar) == 21))
    click(bar, down=arrow)
    check("mouse: the top arrow scrolls back", settles(lambda: value(bar) == 0))
    key("End")
    check("keyboard: End scrolls to the bottom", settles(lambda: value(bar) > 100))
    bottom = value(bar)
    key("Page_Up")
    check("keyboard: Page Up moves up", settles(lambda: value(bar) < bottom))
    bar.get_value_iface().set_current_value(0)
    check("reader: the scroll position can be set", settles(lambda: value(bar) == 0))

    send_mouse(move_to(area.x + area.width / 2, area.y + 20), "down",
               move_to(area.x + area.width / 2, area.y + area.height), "up")
    check("mouse: dragging the thumb reaches the bottom",
          settles(lambda: value(bar) == bottom))


def check_frames():
    for name, role in (("Tools", "tool bar"), ("Empty the Bucket?", "alert"),
                       ("Save changes?", "dialog"), ("0 presses so far", "status bar")):
        roles = [node.get_role_name() for node in walk(Atspi.get_desktop(0))
                 if node.get_name() == name]
        check("reader: %r is announced: %s" % (name, role), role in roles)
    click(find("Empty", "button"))
    check("mouse: a button inside an alert works",
          settles(lambda: find("1 presses so far", "status bar") is not None))


def menu_rows():
    return [node.get_name() for node in walk(Atspi.get_desktop(0))
            if node.get_role_name() == "menu item"]


def check_menus():
    size = find("Size", "combo box")
    click(size)
    check("mouse: a click opens a pop-up menu", settles(lambda: len(menu_rows()) == 3))
    large = find("Large", "menu item")
    click(large)
    check("mouse: a click picks a row and closes the menu", settles(lambda: menu_rows() == []))

    click(size)
    check("keyboard: the chosen row stayed chosen",
          settles(lambda: has(find("Large", "menu item"), Atspi.StateType.CHECKED)))
    key("Escape")
    check("keyboard: Escape closes a menu", settles(lambda: menu_rows() == []))

    key("Down")
    key("Up")
    key("Return")
    click(size)
    check("keyboard: arrows and Enter pick the row above",
          settles(lambda: has(find("Medium", "menu item"), Atspi.StateType.CHECKED)))
    key("Escape")

    area = box(find("File", "combo box"))
    send_mouse(move_to(area.x + 20, area.y + area.height / 2), "down")
    info = box(find("Get Info", "menu item"))
    # A picture of an open menu, for looking at afterwards.
    subprocess.run(["grim", os.path.join(os.environ["WORK"], "menu.png")], check=True)
    send_mouse(move_to(info.x + 30, info.y + info.height / 2), "up")
    check("mouse: press, drag and release picks a command",
          settles(lambda: find("Last command: Get Info", "label") is not None))

    find("File", "combo box").get_action_iface().do_action(0)
    check("reader: a menu can be opened", settles(lambda: len(menu_rows()) == 3))
    find("Duplicate", "menu item").get_action_iface().do_action(0)
    check("reader: a command can be picked",
          settles(lambda: find("Last command: Duplicate", "label") is not None))


def check_hover():
    area = box(find("Back", "button"))
    send_mouse(move_to(area.x + area.width / 2, area.y + area.height / 2))

    def tips():
        return [node.get_name() for node in walk(Atspi.get_desktop(0))
                if node.get_role_name() == "tool tip"]

    check("mouse: resting on a control shows its tooltip",
          settles(lambda: "Go to the folder above" in tips()))
    send_mouse(move_to(600, 900))
    check("mouse: moving away hides the tooltip", settles(lambda: tips() == []))

    area = box(find("Last command: Duplicate", "label"))
    spot = move_to(area.x + 20, area.y + area.height / 2)
    send_mouse(spot, "rightdown", "rightup")
    check("mouse: the right button opens a context menu",
          settles(lambda: len(menu_rows()) == 3))
    key("Down")
    key("Return")
    check("keyboard: a context menu row can be picked",
          settles(lambda: find("Last command: Open", "label") is not None))


def check_icon_button():
    click(find("Previous", "button"))
    check("mouse: an icon button can be pressed",
          settles(lambda: find("2 presses so far", "status bar") is not None))


def chosen(name, role="list item"):
    return has(find(name, role), Atspi.StateType.SELECTED)


def check_pickers():
    click(find("Third page", "toggle button"))
    check("mouse: the third page opens",
          settles(lambda: find("Files", "list box") is not None))

    click(find("Notes", "list item"))
    check("mouse: an icon can be picked", settles(lambda: chosen("Notes")))
    key("Right")
    check("keyboard: Right picks the next icon", settles(lambda: chosen("Games")))

    click(find("Red", "list item"))
    check("mouse: a color can be picked",
          settles(lambda: find("Color: Red", "label") is not None))
    key("Right")
    check("keyboard: Right picks the next color",
          settles(lambda: find("Color: Orange", "label") is not None))

    click(find("15", "list item"))
    check("mouse: a day can be picked", settles(lambda: find("Day: 15", "label") is not None))
    key("Down")
    check("keyboard: Down goes a week later",
          settles(lambda: find("Day: 22", "label") is not None))
    click(find("Later month", "button"))
    check("mouse: the arrow shows the next month",
          settles(lambda: find("January 2027", "label") is not None))
    time.sleep(1)
    subprocess.run(["grim", os.path.join(os.environ["WORK"], "month.png")], check=True)


def check_tree():
    def rows():
        return [node.get_name() for node in walk(find("Folders", "tree"))
                if node.get_role_name() == "tree item"]

    click(find("Recipe, 3 KB", "tree item"))
    check("mouse: a click picks a branch",
          settles(lambda: find("Branch: Recipe", "label") is not None))
    key("Down")
    check("keyboard: Down picks the next branch",
          settles(lambda: find("Branch: Pictures", "label") is not None))
    key("Right")
    check("keyboard: Right opens a folder", settles(lambda: "Cat, 240 KB" in rows()))
    key("Left")
    check("keyboard: Left closes it", settles(lambda: "Cat, 240 KB" not in rows()))
    click(find("Documents, ", "tree item"), across=0.02)
    check("mouse: the triangle closes a folder", settles(lambda: "Letter, 12 KB" not in rows()))


def check_columns():
    def files():
        return [node.get_name().split(",")[0]
                for node in walk(find("Folders", "tree"))
                if node.get_role_name() == "tree item"]

    click(find("Documents, ", "tree item"), across=0.02)
    check("columns: the folder opens again", settles(lambda: "Recipe" in files()))
    size = find("Size", "column header")
    click(size)
    check("mouse: a heading sorts by its column",
          settles(lambda: files().index("Recipe") < files().index("Letter")))
    click(size)
    check("mouse: again turns the order around",
          settles(lambda: files().index("Letter") < files().index("Recipe")))
    subprocess.run(["wtype", "-s", "300", "-M", "ctrl", "-k", "1", "-m", "ctrl"], check=True)
    check("keyboard: Ctrl+1 sorts by name",
          settles(lambda: files()[0] == "Documents" and files()[1] == "Letter"))

    heading = find("Name", "column header")
    area = box(heading)
    middle = area.y + area.height / 2
    send_mouse(move_to(area.x + area.width - 1, middle), "down")
    time.sleep(1.5)
    send_mouse(move_to(area.x + 110, middle), "up")
    check("mouse: a column's edge can be dragged",
          settles(lambda: abs(box(find("Name", "column header")).width - 110) <= 3))
    narrowed = box(find("Name", "column header")).width
    subprocess.run(["wtype", "-s", "300", "-M", "ctrl", "-M", "shift", "-k", "Right",
                    "-m", "shift", "-m", "ctrl"], check=True)
    check("keyboard: Ctrl+Shift+Right widens the sorted column",
          settles(lambda: box(find("Name", "column header")).width == narrowed + 10))


def check_split():
    bar = find("Divider", "separator")
    start = value(bar)
    area = box(bar)
    middle = area.y + area.height / 2
    send_mouse(move_to(area.x + area.width / 2, middle), "down")
    # As with the slider, let the press arrive before moving (see "Known bugs").
    time.sleep(1.5)
    send_mouse(move_to(area.x + 40, middle), "up")
    check("mouse: the divider can be dragged", settles(lambda: value(bar) > start + 25))
    moved = value(bar)
    key("Left")
    check("keyboard: Left moves the divider", settles(lambda: value(bar) == moved - 10))
    bar.get_value_iface().set_current_value(60)
    check("reader: the divider can be set", settles(lambda: value(bar) == 60))


def check_text_area():
    notes = find("Notes", "entry")
    check("reader: several lines can be read",
          contents(notes) == "Dear diary,\nit works.")
    click(notes)
    check("mouse: clicking a text area focuses it",
          settles(lambda: has(notes, Atspi.StateType.FOCUSED)))
    subprocess.run(["wtype", "-s", "300", "-M", "ctrl", "-k", "End", "-m", "ctrl"], check=True)
    pause()
    subprocess.run(["wtype", "-s", "300", " Yes."], check=True)
    check("keyboard: typing goes into a text area",
          settles(lambda: contents(notes).endswith("it works. Yes.")))


def check_rubber_band():
    def marked(count):
        return find("%d marked" % count, "label") is not None

    area = box(find("Desktop", "list box"))
    send_mouse(move_to(area.x + 2, area.y + 2), "down")
    time.sleep(1.5)
    send_mouse(move_to(area.x + area.width - 80, area.y + area.height - 2))
    check("mouse: a dragged box marks the icons it touches", settles(lambda: marked(2)))
    send_mouse(move_to(area.x + area.width - 2, area.y + area.height - 2))
    check("mouse: a bigger box marks more", settles(lambda: marked(3)))
    send_mouse("up")

    # Carry them, and take a picture of the outlines on the way.
    icon = box(find("Mail", "list item"))
    send_mouse(move_to(icon.x + icon.width / 2, icon.y + icon.height / 2), "down")
    time.sleep(1.5)
    send_mouse(move_to(icon.x + 90, icon.y + 70))
    time.sleep(1)
    subprocess.run(["grim", os.path.join(os.environ["WORK"], "carry.png")], check=True)
    send_mouse("up")
    check("mouse: carrying keeps all of them marked", settles(lambda: marked(3)))
    click(find("List", "list item"))
    check("mouse: a click marks just one", settles(lambda: marked(1)))


def show_second_page():
    click(find("Second page", "toggle button"))
    check("mouse: the second page opens",
          settles(lambda: find("Lines", "scroll bar") is not None))


# Wait for the window to appear, then give the virtual mouse one harmless move:
# the first thing a new pointer does can be lost.
if not settles(lambda: find("Click me", "check box"), seconds=90):
    print("FAIL  the gallery never appeared")
    sys.exit(1)
pause()
send_mouse(move_to(600, 750))

def check_right_to_left():
    fonts, looks = find("Fonts", "page tab"), find("Looks", "page tab")
    check("right to left: the first tab is on the right", box(looks).x > box(fonts).x)
    looks.get_component_iface().grab_focus()
    pause()
    key("Left")
    check("right to left: Left picks the next tab",
          settles(lambda: has(fonts, Atspi.StateType.SELECTED)))

    slider = find("Volume", "slider")
    click(slider, across=0.02)
    check("right to left: the left end of a slider is the most",
          settles(lambda: value(slider) == 100))
    slider.get_component_iface().grab_focus()
    pause()
    key("Right")
    check("right to left: Right goes down", settles(lambda: value(slider) == 90))

    click(find("Third page", "toggle button"))
    check("right to left: the third page opens",
          settles(lambda: find("Files", "list box") is not None))
    click(find("Notes", "list item"))
    key("Left")
    check("right to left: Left picks the next icon", settles(lambda: chosen("Games")))

    click(find("Documents, ", "tree item"))
    key("Right")
    check("right to left: Right closes a folder",
          settles(lambda: not has_item("Recipe, 3 KB")))
    key("Left")
    check("right to left: Left opens it", settles(lambda: has_item("Recipe, 3 KB")))
    click(find("Documents, ", "tree item"), across=0.98)
    check("right to left: the triangle is on the right",
          settles(lambda: not has_item("Recipe, 3 KB")))

    bar = find("Divider", "separator")
    start = value(bar)
    bar.get_component_iface().grab_focus()
    pause()
    key("Left")
    check("right to left: Left widens the first pane", settles(lambda: value(bar) == start + 10))

    click(find("Second page", "toggle button"))
    settles(lambda: find("Lines", "scroll bar") is not None)
    lines = find("Lines", "scroll bar")
    check("right to left: the scroll bar is left of the words",
          settles(lambda: box(lines).x < box(find("Line number 1", "label")).x))
    click(lines, down=1 - 8 / box(lines).height)
    check("right to left: its arrow still scrolls", settles(lambda: value(lines) == 21))


def has_item(name):
    try:
        find(name, "tree item")
    except LookupError:
        return False
    return True


tests = (check_label, check_disabled, check_checkbox, check_slider, check_stepper, check_tabs_and_triangle,
             check_tab_arrows,
             check_tab_key, check_group, check_text_fields, check_list,
             show_second_page, check_scroll, check_menus, check_hover, check_frames, check_icon_button,
             check_pickers, check_tree, check_columns, check_split,
             check_text_area, check_rubber_band)
if sys.argv[2:] == ["rtl"]:
    tests = (check_right_to_left,)

for test in tests:
    try:
        test()
    except Exception as error:
        check("%s stopped: %r" % (test.__name__, error), False)

mouse.stdin.close()
sys.exit(1 if failures else 0)
