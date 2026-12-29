# The second and third pages: ways of using their controls that second_page.py
# and third_page.py do not try.

import time

from reader import Atspi, check, chosen, click, find, has, key, pause, presses_so_far, settles


def focus(node):
    node.get_component_iface().grab_focus()
    pause()


def check_framed_buttons():
    before = presses_so_far()

    def status(more):
        return presses_so_far() == before + more

    previous = find("Previous", "button")
    focus(previous)
    key("space")
    check("keyboard: an icon button can be pressed", settles(lambda: status(1)))
    previous.get_action_iface().do_action(0)
    check("reader: an icon button can be pressed", settles(lambda: status(2)))
    save = find("Save", "button")
    focus(save)
    key("Return")
    check("keyboard: a button in a sheet can be pressed", settles(lambda: status(3)))


def check_switched_off():
    row = find("Second", "list item")
    check("reader: a switched off row is reported as disabled",
          not has(row, Atspi.StateType.ENABLED))
    click(row)
    time.sleep(1)
    check("mouse: a switched off list ignores a click",
          not has(row, Atspi.StateType.SELECTED))
    check("reader: a switched off menu is reported as disabled",
          not has(find("Off menu", "combo box"), Atspi.StateType.ENABLED))


def check_picking_by_reader():
    for name, role in (("Work", "list item"), ("Blue", "list item")):
        find(name, role).get_action_iface().do_action(0)
        check("reader: %r can be picked" % name, settles(lambda: chosen(name, role)))
    find("9", "list item").get_action_iface().do_action(0)
    check("reader: a day can be picked",
          settles(lambda: find("Day: 9", "label") is not None))
    find("Documents, ", "tree item").get_action_iface().do_action(0)
    check("reader: a branch can be picked",
          settles(lambda: find("Branch: Documents", "label") is not None))
    size = find("Size", "column header")
    size.get_action_iface().do_action(0)
    check("reader: a heading can be pressed",
          settles(lambda: has(find("Size", "column header"), Atspi.StateType.ENABLED)
                  and find("Folders", "tree") is not None))
