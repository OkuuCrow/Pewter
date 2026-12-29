# Checks for what turns around when reading right to left.


from reader import Atspi
from reader import (pause, settles, key, find, has, box, click, value, check, chosen, has_item)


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
    # Wait for the click, or the arrow can arrive before it on a slow machine.
    settles(lambda: chosen("Notes"))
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
