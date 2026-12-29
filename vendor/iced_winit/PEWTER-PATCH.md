# Why this copy exists

Source: https://github.com/pop-os/iced, commit 0fd022e, folder winit.

Five fixes, in src/lib.rs and src/a11y.rs (search for "Pewter patch"):

1. The fork creates a screen reader adapter for every window but never sends it
   the widgets, so a screen reader sees empty windows. The code that did was
   removed upstream in commit 93bc4bbd.
2. A screen reader's request (such as "press this button") does not wake the
   event loop, so nothing happens until the user moves the mouse.
3. The focused widget is never reported (the window always is), so a screen
   reader stays silent while someone moves with Tab.
4. Window events are never passed to the adapter, so no window is ever marked
   as active and focus is not reported.
5. Waiting events are all given the mouse's newest position, so a slow program
   sees a press where the mouse went afterwards (src/pewter_batch.rs).

https://github.com/pop-os/libcosmic/issues/1569 reports the first one.

Delete this folder when upstream sends tree updates again.
See docs/decisions/0001-toolkit.md.
