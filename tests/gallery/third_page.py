# Checks for grids, pickers, trees, split views, and text boxes.

import os
import subprocess
import time

from reader import Atspi
from reader import (pause, settles, send_mouse, move_to, key, walk, find, has, box, click, value, check, contents, chosen)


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
