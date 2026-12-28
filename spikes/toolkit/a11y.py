# Presses the "Open menu" button through the accessibility tree, the way a screen
# reader does, and prints the tree on the way. run.sh calls this.

import sys, time, gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

def walk(node, depth, found):
    name, role = node.get_name(), node.get_role_name()
    print("  " * depth + f"{role} [{name}]")
    if role == "button":
        found.append(node)
    for i in range(node.get_child_count()):
        walk(node.get_child_at_index(i), depth + 1, found)

desktop = Atspi.get_desktop(0)
buttons = []
for i in range(desktop.get_child_count()):
    app = desktop.get_child_at_index(i)
    print("app:", app.get_name(), app.get_child_count())
    if app:
        walk(app, 0, buttons)
menu = [b for b in buttons if b.get_name() == "Open menu"]
if not menu:
    sys.exit("no button named 'Open menu' in the tree")
action = menu[0].get_action_iface()
print("actions:", action.get_n_actions() if action else 0)
if action:
    print("do_action:", action.do_action(0))
time.sleep(2)
