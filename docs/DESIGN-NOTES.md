# Where the design does not match reality

Checked on 2026-12-28.

## Impossible

**5.3: "Apps that know how to reconnect stay alive."** Few do. GTK ends the
process when the compositor goes away
([source](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gdk/wayland/gdkeventsource.c),
see `_exit`), so GTK apps and unsaved work in them are lost. Qt 6.6 and newer can
reconnect if `QT_WAYLAND_RECONNECT=1` is set. X11 apps die with Xwayland.
*Suggestion:* keep the reconnect and session-restore work, but treat a
compositor crash as something that can lose work, so it must not happen.

## Out of date or incomplete

- **4.2:** the default toolkit needs seven workarounds. See
  [decisions/0001-toolkit.md](decisions/0001-toolkit.md).
- **4.1 and 25:** Smithay at the pinned commit has no code for color-management,
  color-representation, tearing-control, ext-workspace, wlr foreign toplevel
  management, output management, output power, gamma control, wlr screencopy,
  toplevel drag, session management, KDE appmenu, or gtk-shell. We write them.
  HDR (28) waits on color management.
- **36 and 37:** Debian 13 stable ships Rust 1.85
  ([versions](https://tracker.debian.org/pkg/rustc)). The toolkit needs 1.92.
  *Suggestion:* build Debian packages with `rustc` from trixie-backports.

## Small corrections

- **6.1:** some custom accents reach 4.5:1 with neither white nor the near-black
  ink. The code falls back to pure black, which always works.
- **6.3:** the fonts in `design/html/fonts` cover Latin only. `data/fonts` has
  the full files from [google/fonts](https://github.com/google/fonts).

## To test before relying on it

- **8.2, browsers:** Firefox reportedly needs `widget.gtk.global-menu.enabled`
  and `widget.gtk.global-menu.wayland.enabled`
  ([Mozilla bug](https://bugzilla.mozilla.org/show_bug.cgi?id=1419151)).
  Not tried here.
