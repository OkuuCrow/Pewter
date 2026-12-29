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
- [x] CI on GitHub: format, lint, tests, dependency checks
- [x] Gallery showing every control in all four looks (three pages)

### Controls

A ticked control was used with mouse, keyboard or screen reader in headless
Sway, on the Pewter look. `tests/gallery/run.sh` repeats them.

- [x] Button, default button, toggle button
- [x] Checkbox (with mixed state), radio button
- [x] Progress bar
- [x] Slider (plain and with ticks), stepper (repeats while held)
- [x] Disclosure triangle
- [x] Group box
- [x] Tabs joined to their page
- [x] Arrow keys moving between tabs
- [x] Label (screen readers can read it) and panel
- [x] Icon button
- [x] Progress bar "working" stripes
- [x] Spinner, level meter
- [x] Text, password and search fields (a screen reader can read them; AccessKit
      cannot yet let one edit them)
- [x] Multi-line text (a screen reader can read it, not edit it)
- [x] Pop-up menu and menu (no submenus yet)
- [x] Context menu, tooltip
- [x] Scroll bar and scroll view (arrows at each end; follows the Tab key)
- [x] Split view (side by side only)
- [x] List (arrows, Home and End; does not scroll on its own)
- [x] Icon grid
- [x] Tree list with resizable, sortable columns
- [x] Date picker, color picker
- [x] Alert, sheet, toolbar, status line (drawn and named for screen readers; an
      alert does not yet block its window or answer Enter and Escape)
- [x] Drag ghost, rubber band selection (in icon grids; dropping is left to the
      app)
- [x] Hover, pressed, focused and disabled looks (any control can be switched
      off with `disabled`; picked rows have no separate pressed look)
- [x] Right-to-left layout for every control (mirrored and tested; the
      multi-line text box still starts its lines on the left, because the
      toolkit's editor cannot align them; no right-to-left language has been
      typed into it)
- [x] Pictures of the gallery at 100, 125, 150 and 200%, compared by
      `tests/pictures/run.sh` (made and checked on Fedora, and run in CI)
- [x] Automated mouse, keyboard and screen reader tests
      (`tests/gallery/run.sh`, run in CI; dragging a selection box has no
      keyboard or screen reader version to test)

### Known bugs

- [x] A screen reader was told a disabled button is enabled. Fixed by patching
      AccessKit's Linux adapter (`vendor/accesskit_atspi_common`).

- [x] When an app lagged, a mouse press could be given the mouse's newer
      position. Fixed in `vendor/iced_winit`.

- [x] Animation was too expensive (about 70% of a processor core). Fixed; see
      "Drawing cost" in [the toolkit decision](decisions/0001-toolkit.md).

- [ ] Slate's pixel font should scale only by whole numbers (the design says
      so), but at 125 and 150% it is stretched like any other font. **Needs the
      owner's choice**, described in [the milestone report](milestones/0.md).

### To finish

- [ ] The owner has tried the gallery
- [x] `docs/milestones/0.md`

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
