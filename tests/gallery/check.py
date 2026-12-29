# Uses the gallery the way a person would (mouse, keyboard, screen reader) and
# checks what happens. Results are read from the accessibility tree, which is
# what a screen reader sees. run.sh starts this inside a headless Sway, once for
# each reading direction.
#
# Only the first look (Pewter) is exercised: all four share the same code.

import os
import sys

# This script runs isolated (python3 -I), which leaves its own folder out.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from reader import find, mouse, failures, check, move_to, pause, send_mouse, settles
import first_page as first
import more_first
import hover_looks
import more_later
import right_to_left
import second_page as second
import third_page as third

LEFT_TO_RIGHT = (
    first.check_label, first.check_disabled, first.check_checkbox, first.check_slider,
    first.check_stepper, first.check_tabs_and_triangle, first.check_tab_arrows,
    first.check_tab_key, first.check_group, first.check_text_fields, first.check_list,
    hover_looks.check_first_page,
    more_first.check_presses, more_first.check_triangle_and_tabs, more_first.check_numbers,
    second.show_second_page, second.check_scroll, second.check_menus, second.check_hover,
    second.check_frames, second.check_icon_button, more_later.check_framed_buttons,
    more_later.check_switched_off,
    hover_looks.check_second_page,
    third.check_pickers, hover_looks.check_third_page, third.check_tree, third.check_columns, third.check_split,
    third.check_text_area, third.check_rubber_band, more_later.check_picking_by_reader,
)

# Wait for the window to appear, then give the virtual mouse one harmless move:
# the first thing a new pointer does can be lost.
if not settles(lambda: find("Click me", "check box"), seconds=90):
    print("FAIL  the gallery never appeared")
    sys.exit(1)
pause()
send_mouse(move_to(600, 750))

tests = LEFT_TO_RIGHT
if sys.argv[2:] == ["rtl"]:
    tests = (right_to_left.check_right_to_left,)

for test in tests:
    try:
        test()
    except Exception as error:
        check("%s stopped: %r" % (test.__name__, error), False)

mouse.stdin.close()
sys.exit(1 if failures else 0)
