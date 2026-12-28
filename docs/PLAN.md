# Plan

A box is ticked only when the thing has been seen working. A milestone is
finished when it builds without warnings, tests pass, docs are updated, and the
owner has tried it.

## Milestone 0: Foundation (in progress)

- [x] Private repository, licenses, readme
- [x] Workspace and lint rules
- [x] Decision records and notes on the design
- [x] Toolkit test: layer-shell bar, popup, input method, drag and drop, screen
      reader (headless Sway only)
- [x] Look files and the loader, with tests
- [ ] CI: written, and its steps pass in a clean Fedora 45 container, but it has
      not run on GitHub yet
- [ ] Gallery showing every control in all four looks

### Controls

Mouse, keyboard and screen reader use were checked by hand in headless Sway on
the Pewter look. Not every control was tried with every one of the three.

- [x] Button, default button, toggle button
- [x] Checkbox (with mixed state), radio button
- [x] Progress bar
- [ ] Label and panel: shown, but no screen reader text yet
- [ ] Icon button
- [ ] Progress bar "working" stripes
- [ ] Text, password, search and multi-line fields
- [ ] Pop-up menu, menu, context menu, tooltip
- [ ] Stepper, slider (plain and with ticks), scroll bar
- [ ] Tabs, group box, split view, disclosure triangle
- [ ] List, tree list, icon grid
- [ ] Date picker, color picker
- [ ] Alert, sheet, toolbar, status line
- [ ] Spinner, level meter, drag ghost, rubber band selection
- [ ] Right-to-left layout for every control
- [ ] Pictures of every control in every look at 100, 125, 150 and 200%,
      compared by a test
- [ ] Automated tests for mouse, keyboard and screen reader use

### Known bugs

- [ ] A screen reader is told a disabled **button** is enabled. AccessKit's
      Linux adapter (`atspi-common/src/node.rs`) reports "disabled" only for
      roles that can be read-only. The button still cannot be pressed.

### To finish

- [ ] The owner has tried the gallery
- [ ] `docs/milestones/0.md`

## Later milestones

- [ ] 1: Windows
- [ ] 2: It stays up (nothing else starts until this passes on both machines)
- [ ] 3: Menus
- [ ] 4: Files
- [ ] 5: Plugged in
- [ ] 6: First daily use
- [ ] 7: Panels
- [ ] 8: The good stuff
- [ ] 9: Apps
- [ ] 10: 1.0
