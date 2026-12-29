# Checks for scroll bars, menus, tooltips, and framed places.

import os
import subprocess

from reader import Atspi
from reader import (pause, presses_so_far, settles, send_mouse, move_to, key, walk, find, has, box, click, value, check, menu_rows)


def show_second_page():
    click(find("Second page", "toggle button"))
    check("mouse: the second page opens",
          settles(lambda: find("Lines", "scroll bar") is not None))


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
    bar.get_component_iface().grab_focus()
    pause()
    key("Tab")
    check("keyboard: Tab scrolls to a control that was out of sight",
          settles(lambda: value(bar) == bottom))
    bar.get_value_iface().set_current_value(0)
    check("the view does not snap back to it", settles(lambda: value(bar) == 0))

    bar.get_value_iface().set_current_value(0)
    words = box(find("Line number 2", "label"))
    send_mouse(move_to(words.x + 20, words.y + 5), "wheel 2")
    check("mouse: the wheel scrolls down", settles(lambda: value(bar) > 0))
    send_mouse("wheel -2")
    check("mouse: the wheel scrolls back up", settles(lambda: value(bar) == 0))
    send_mouse(move_to(area.x + area.width / 2, area.y + 20), "down",
               move_to(area.x + area.width / 2, area.y + area.height), "up")
    check("mouse: dragging the thumb reaches the bottom",
          settles(lambda: value(bar) == bottom))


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
    find("Back", "button").get_component_iface().grab_focus()
    check("keyboard: a focused control shows its tooltip",
          settles(lambda: "Go to the folder above" in tips()))
    key("Tab")
    check("keyboard: it goes when the focus moves on", settles(lambda: tips() == []))

    area = box(find("Last command: Duplicate", "label"))
    spot = move_to(area.x + 20, area.y + area.height / 2)
    send_mouse(spot, "rightdown", "rightup")
    check("mouse: the right button opens a context menu",
          settles(lambda: len(menu_rows()) == 3))
    key("Down")
    key("Return")
    check("keyboard: a context menu row can be picked",
          settles(lambda: find("Last command: Open", "label") is not None))


def check_frames():
    for name, role in (("Tools", "tool bar"), ("Empty the Bucket?", "alert"),
                       ("Save changes?", "dialog"), ("%d presses so far" % presses_so_far(), "status bar")):
        roles = [node.get_role_name() for node in walk(Atspi.get_desktop(0))
                 if node.get_name() == name]
        check("reader: %r is announced: %s" % (name, role), role in roles)
    before = presses_so_far()
    click(find("Empty", "button"))
    check("mouse: a button inside an alert works",
          settles(lambda: presses_so_far() == before + 1))


def check_icon_button():
    before = presses_so_far()
    click(find("Previous", "button"))
    check("mouse: an icon button can be pressed",
          settles(lambda: presses_so_far() == before + 1))
