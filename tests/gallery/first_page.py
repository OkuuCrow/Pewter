# Checks for the controls on the gallery's first page.

import subprocess
import time

from reader import Atspi
from reader import (pause, settles, send_mouse, move_to, key, walk, find, has, box, click, value, check, contents)


def check_label():
    words = [node.get_name() for node in walk(Atspi.get_desktop(0))
             if node.get_role_name() == "label"]
    check("reader: plain text can be read", "Pressed 0 times" in words)


def check_disabled():
    button = find("Disabled", "button")
    check("reader: a disabled button is reported as disabled",
          not has(button, Atspi.StateType.ENABLED))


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
