# 0001: Interface toolkit

Date: 2026-12-28. Status: chosen, with seven workarounds and one build setting.

## Decision

`pewter-ui` is built on the COSMIC fork of iced:

- https://github.com/pop-os/iced at `0fd022eb8c086ca9c6a0312adb2e0597977beb25`
- popup anchor types from https://github.com/pop-os/cosmic-protocols at
  `7410f60f26c711ee4b69e42453cb913fbfeb1922`

Only the iced fork is used, not libcosmic. Pewter draws its own controls.

## How it was tested

`spikes/toolkit/run.sh` (inside a Fedora 45 toolbox) starts Sway with no screen
and checks a layer-shell bar, a popup menu, a text field with the fcitx5 pinyin
input method, drag and drop between two windows, and pressing a button by name
through the accessibility tree. All passed.

## What did not work as shipped

| Problem | What we do |
|---|---|
| Input method text is thrown away on layer surfaces unless `iced_winit` has the `single-instance` feature | Turn the feature on. It controls only that one line |
| The bundled AccessKit waits for `ScreenReaderEnabled`, which at-spi2-core 2.62 does not have | `vendor/accesskit_unix`, one line |
| Widgets are never sent to the screen reader (libcosmic issue 1569) | `vendor/iced_winit` |
| A screen reader's "press" waits until something else wakes the app | `vendor/iced_winit` |
| The focused widget is never reported, only the window | `vendor/iced_winit` |
| Window events never reach the adapter, so no window is marked active | `vendor/iced_winit` |
| Disabled buttons are reported to screen readers as enabled | `vendor/accesskit_atspi_common` |
| Built without optimization, the software renderer takes up to 0.9 s per frame at 1200 × 760 | Optimize libraries in development builds (`Cargo.toml`) |

With optimization, a release build of the gallery took about 8 ms for a small
change and 58 ms at worst, in headless Sway. That worst case is more than three
frames at 60 Hz, so frame time needs watching as windows get bigger.

All changes to upstream code are in `vendor/changes.patch`.

## Drawing cost

Profiled with Valgrind while the gallery animated (release build, 1200 × 1040).
The top two functions were in `tiny-skia`: applying the clip mask (`mask_u8`,
about a third of all instructions) and filling color.

The likely reason, from reading `iced_tiny_skia`: to repaint a small changed
area, it draws **every** shape touching that area in full, through a mask that
throws away the pixels outside it. A window-sized background is therefore
processed completely for each spinner that turns. This has not been proved by
changing it.

Choices, none taken yet:

1. Patch `iced_tiny_skia` to cut plain rectangles down to the changed area
   before drawing them. Small change, but one more patched library.
2. Draw with the graphics card (`wgpu`) where there is one, and keep the
   software renderer as the fallback the recovery plan needs anyway.
3. Report it upstream and wait.

This has to be settled before the menu bar, which must be cheap all day.

## Rules that follow from this

- Every `pewter-ui` widget must implement `a11y_nodes`, and wrappers must pass
  their child's nodes through. The test's drag widget does not, and its windows
  look empty to a screen reader.
- Widgets need IDs that stay the same between redraws, or a screen reader's
  "press" misses. Create the ID once and keep it.
- iced's own text field has no screen reader support (libcosmic issue 1429).
  Ours has to provide it.
- A drag needs the window it starts from, not only the widget.
- The fork has `todo!()` and `unwrap` calls in its Wayland window code. A panic
  in a shell part is survivable because it restarts. It must never be linked
  into `pewter-comp`.

## What was not tested

- Orca actually speaking. The test reads the same tree Orca reads, but nobody
  has listened to it.
- Real hardware, KWin, or Pewter's own compositor. Only headless Sway.
- A second toolkit. The plan was to build one if the first failed. The first failed
  as shipped and passed after small fixes, so none was built. The fallback
  would be GTK 4 with gtk4-layer-shell: its accessibility is mature, but drawing
  every control ourselves is more work there.

## Cost to watch

We now carry patched upstream code. Moving the pinned commit means checking
whether each workaround is still needed.
