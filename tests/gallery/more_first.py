# Fills in the ways of using the first page's controls that first_page.py does
# not try: every one should work by mouse, keyboard, and screen reader.

from reader import Atspi, box, check, click, find, has, key, pause, settles, value, walk


def presses():
    """The number in "Pressed N times", which many gallery controls add to."""
    for node in walk(Atspi.get_desktop(0)):
        words = node.get_name() or ""
        if words.startswith("Pressed ") and words.endswith(" times"):
            return int(words.split()[1])
    raise LookupError("no count of presses")


def focus(node):
    node.get_component_iface().grab_focus()
    check("reader: focus moves to %r" % node.get_name(),
          settles(lambda: has(node, Atspi.StateType.FOCUSED)))


def three_ways(name, role):
    """A control that counts a press, tried all three ways."""
    control = find(name, role)
    before = presses()
    click(control)
    check("mouse: %r can be pressed" % name, settles(lambda: presses() == before + 1))
    focus(control)
    key("space")
    check("keyboard: Space presses %r" % name, settles(lambda: presses() == before + 2))
    control.get_action_iface().do_action(0)
    check("reader: %r can be pressed" % name, settles(lambda: presses() == before + 3))


def check_presses():
    three_ways("Button", "button")
    three_ways("Default", "button")
    three_ways("Off", "toggle button")
    three_ways("Not picked", "radio button")


def check_triangle_and_tabs():
    def triangle():
        return find("More details", "toggle button")

    def is_open():
        return has(triangle(), Atspi.StateType.PRESSED)

    before = is_open()
    click(triangle())
    check("mouse: a triangle opens and closes", settles(lambda: is_open() != before))
    triangle().get_action_iface().do_action(0)
    check("reader: a triangle opens and closes", settles(lambda: is_open() == before))

    sounds = find("Sounds", "page tab")
    sounds.get_action_iface().do_action(0)
    check("reader: a tab can be picked",
          settles(lambda: has(sounds, Atspi.StateType.SELECTED)))


def check_numbers():
    stepper = find("Volume steps", "spin button")
    stepper.get_value_iface().set_current_value(50)
    check("reader: a stepper can be set", settles(lambda: value(stepper) == 50))
    focus(stepper)
    key("Up")
    check("keyboard: Up counts a stepper up", settles(lambda: value(stepper) == 60))

    ticks = find("Balance", "slider")
    click(ticks, across=0.99)
    check("mouse: a slider with marks can be clicked", settles(lambda: value(ticks) == 100))

    roles = {node.get_name(): node for node in walk(Atspi.get_desktop(0))
             if node.get_name() in ("Copying", "Microphone", "Looking", "Loading")}
    check("reader: every bar and the spinner can be found", len(roles) == 4)
    check("reader: a progress bar says how far it is", value(roles["Copying"]) == 70)
    check("reader: a level meter says how strong", value(roles["Microphone"]) == 45)
    pause()
    check("a progress bar is as wide as it looks", box(roles["Copying"]).width == 180)
