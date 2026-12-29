# Controls must look different under the mouse, so people can tell what they are
# about to press.

from reader import find, lights_up


def check_first_page():
    lights_up("a button", find("Button", "button"))
    slider = find("Volume", "slider")
    lights_up("a slider's knob", slider, across=(slider.get_value_iface().get_current_value()
                                                  / 100) * 0.94 + 0.03)
    lights_up("a stepper arrow", find("Volume steps", "spin button"), down=0.25)
    lights_up("a text field", find("Name", "entry"))
    lights_up("a list row", find("Orange Stick", "list item"), across=0.8)


def check_second_page():
    bar = find("Lines", "scroll bar")
    lights_up("a scroll arrow", bar, down=1 - 8 / 150)
    lights_up("a menu button", find("File", "combo box"))


def check_third_page():
    lights_up("a tree row", find("Pictures, ", "tree item"), across=0.8)
    lights_up("an icon", find("Work", "list item"))
    lights_up("a column heading", find("Size", "column header"))
    lights_up("the divider", find("Divider", "separator"))
