# How pewter-ui controls work

The code is in `crates/pewter-ui/src/hard/`. This page explains the ideas
behind it, for someone who has written some Rust but never a toolkit widget.

## The program loop

An app is three things: a **state** (a plain struct), an **update** function
that changes the state when a **message** arrives, and a **view** function that
describes what the window should look like for that state. Controls never change
the state themselves. A button only says "I was pressed" by sending the message
you gave it. `hard/app.rs` connects your three things to the toolkit.

## Widgets are rebuilt all the time

After a message, `view` runs again and builds brand new widgets. So a widget
cannot remember anything in its own fields. The toolkit keeps a small box of
state next to each widget's position and hands it back every time. Ours is
`Memory`: the ID, whether the mouse button is held on it, and whether it has
keyboard focus.

The ID matters more than it looks. A screen reader reads the list of controls,
and later says "press number 41". If each rebuild made a new ID, number 41
would no longer exist and nothing would happen.

## One widget, five controls

Buttons, default buttons, toggles, checkboxes and radios differ in how they are
drawn but not in how they are used. `hard/pressable.rs` handles input once.
`pressable_draw.rs` draws them, and `pressable_a11y.rs` describes them to
screen readers.

A click counts only if the mouse button is **released** over the control. That
way you can change your mind by dragging away before letting go.

## Sliders, steppers and group boxes

`hard/range.rs` is both the slider and the stepper. The number belongs to the
app: the widget is told what it is and sends a message asking for a new one.
The arithmetic is in `range_math.rs`, apart from the widget, so it has tests.

`hard/group_box.rs` is a **wrapper**: a widget with other widgets inside. It has
to hand layout, events, focus, pop-ups and the screen reader tree on to its
contents. Forgetting one breaks just that one thing, which is easy to miss.

`hard/text_field.rs` is also a wrapper, around the toolkit's own text field.
Editing text well is hard, so we keep theirs and add what a screen reader needs:
the contents as a child "run" of characters, and the caret as a position in it.

## Drawing text yourself

Most controls hold the toolkit's text element for their words. Menus, grids and
trees draw words directly instead. When you do, give both the text and its
clipping box a real size. An endless one (`f32::INFINITY` or
`Rectangle::INFINITE`) looks fine, but the toolkit works out what to repaint from
those numbers: it once left old words on the screen, and once made every mouse
movement cost two hundred times as much.

## Keep the number of pieces steady

A control draws a list of rectangles. To find what to repaint, the toolkit
compares the list with the last frame's, first with first, second with second.
If your control draws one rectangle more than last time, every rectangle after
it, in the whole window, looks different and is repainted. For anything that
animates, or changes as the mouse moves, draw the same number every time and
make the unused ones see-through (`Color::TRANSPARENT`). The striped bar, the
level meter and the row highlights do this. Before they did, the striped bar
alone cost most of a processor core.

## Right to left

`direction.rs` holds one setting for the whole program. A control keeps doing
its sums left to right and then mirrors the result:

- `flip(part, whole)` mirrors a rectangle before it is drawn.
- `start(left, width, whole)` mirrors where a child is placed in `layout`.
- `x(across, whole)` mirrors a mouse position before testing what it hit.

Arrow keys swap too, because Left and Right mean "towards the start" and
"towards the end" differently. Rows are flipped on screen rather than having
their lists reversed, so the Tab key still goes in reading order.

A picture such as a "back" arrow is not mirrored for you. Choose the other one
when `right_to_left()` is true, as the date picker does.

## Testing it

`tests/gallery/run.sh` uses the gallery with a virtual mouse, keyboard and
screen reader inside a Sway that has no screen, so your desktop is left alone.
Run it in a toolbox that has the packages listed at the top of the script.

`tests/pictures/run.sh` draws the gallery (the first page at four scales, the
others at one) and compares each picture with a saved one. After a deliberate change, run it with `--update` and
look at the new pictures before committing them.

## What a new control must do

1. Work with the mouse.
2. Work with only the keyboard: Tab reaches it; Space, Enter or the arrows use
   it.
3. Tell screen readers its name, role and state.
4. Look right in all four looks. Add it to the gallery and look.
5. Have no colors or sizes written into it: take them from the look and from
   `pewter-theme`'s metrics.
