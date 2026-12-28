<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="data/branding/pewter-banner-light.svg">
    <img src="data/branding/pewter-banner.svg" alt="Pewter" width="520">
  </picture>
</p>

A desktop environment for Linux, inspired by classic desktops of the 90s and
built on Wayland.

> **It is not usable yet.** Work is at milestone 0, the foundation. There is no
> compositor and nothing to log in to. What runs today is a gallery of the
> controls.

## What runs today

![The control gallery, showing buttons, checkboxes, radio buttons, progress bars, tabs, sliders, text fields and lists in the Pewter, Polished, Slate and Midnight looks](tests/pictures/expected/gallery-200.png)

This is the first of three pages in `pewter-gallery`, which draws every control
in all four looks. The other two pages have scroll bars, menus, alerts and
toolbars, then icon grids, date and color pickers, a tree, a split view and a
multi-line text box.

![Menus, a scroll view, a toolbar and two alert boxes in the four looks](tests/pictures/expected/second-100.png)

![Icon grids, color and date pickers, a tree list, a split view and a text box in the four looks](tests/pictures/expected/third-100.png)

Every control also lays out right to left, for languages that read that way:

![The third gallery page mirrored for right-to-left reading](tests/pictures/expected/right-to-left-third-100.png)

The looks:

| Look | What it is like |
|---|---|
| **Pewter** | The everyday look: soft grays and a teal accent |
| **Polished** | Rounder and glossier, with a plum accent |
| **Slate** | Flat black and white, with a pixel font |
| **Midnight** | Dark, with an amber accent |

## What Pewter is meant to be

- **One menu bar** at the top of the screen, belonging to the app in front.
- **Windows that roll up** into their title bar.
- **A spatial file manager.** A folder is a window, and it opens where you left
  it, with the icons where you put them.
- **Drives and files on the desktop**, and things you can drag onto things.
- **Small settings panels** that each do one job.
- **Crisp and quiet drawing:** one pixel lines, hard shadows, no blur.

Stability comes first. A crash in one part should not take your windows or your
work with it.

## How it works

### The code that exists

```mermaid
flowchart LR
    looks["data/looks/*.toml<br/>colors and shapes"] --> theme["pewter-theme<br/>reads the looks,<br/>holds the sizes"]
    theme --> ui["pewter-ui<br/>every control"]
    ui --> gallery["pewter-gallery<br/>(later: the bar, panels, apps)"]
    toolkit["iced toolkit<br/>(COSMIC fork)"] --> ui
    toolkit <--> wayland["Wayland compositor"]
    toolkit <--> reader["Screen reader"]
```

**A look is a text file.** Every color and shape choice is in one TOML file, so
changing a look needs no Rust. The four built-in ones are compiled into the
program, so it can always draw even if data files go missing. Tests check that
text stays readable against its background.

**Apps describe, controls report.** An app keeps its state in a plain struct.
A `view` function describes what the window should show for that state. When you
use a control, it sends a message, an `update` function changes the state, and
the window is described again. Controls never change the state themselves.

**Every control is Pewter's own.** The toolkit underneath handles windows, input
and drawing. `pewter-ui` decides what each control looks like and how it
behaves, and apps import only `pewter-ui`, so the toolkit can be replaced.

**Three ways to use everything.** Mouse, keyboard alone, and screen reader. A
control has to tell the screen reader its name, its role and its state.

**Hard code is kept apart.** Widget internals live in `hard/` folders with long
explanations. See [how the controls work](docs/learn/widgets.md) and
[how looks work](docs/learn/looks.md).

### The desktop that is planned

None of this is built yet. Each part will be its own program, so that a crash
stays small.

```mermaid
flowchart TB
    session["pewter-session<br/>starts and restarts everything"]
    session --> comp["pewter-comp<br/>compositor, window frames, input, screens"]
    session --> shell["shell parts<br/>menu bar, desktop and folders,<br/>notifications, search, lock screen"]
    session --> services["services<br/>file operations, settings, portals"]
    shell <--> comp
    shell <-- D-Bus --> services
    apps["your apps"] <-- Wayland --> comp
```

- The compositor will be built on [Smithay](https://github.com/Smithay/smithay).
- If the menu bar or file manager dies, it is restarted and your windows are not
  touched.
- File copies and moves run in their own process with a journal, so an
  interrupted job can be finished or cleanly undone.

## Progress

| # | Milestone | State |
|---|---|---|
| 0 | Foundation: workspace, look loader, toolkit test, controls | **In progress** |
| 1 | Windows: the compositor, moving and resizing, a terminal | Not started |
| 2 | It stays up: supervisor, recovery, safe mode | Not started |
| 3 | Menus | Not started |
| 4 | Files | Not started |
| 5 | Network, sound, power, notifications, lock screen | Not started |
| 6 | First daily use | Not started |
| 7–10 | Settings panels, extras, apps, 1.0 | Not started |

The detailed checklist, including known bugs, is in [docs/PLAN.md](docs/PLAN.md).

## Art

The icons and wallpapers are already drawn.

![Pewter's desktop icons](docs/images/icons.png)

| Lake, day | Lake, dusk | Lake, night |
|---|---|---|
| ![A pixel art lake by day](data/wallpapers/lake-day.png) | ![A pixel art lake at dusk](data/wallpapers/lake-dusk.png) | ![A pixel art lake at night](data/wallpapers/lake-night.png) |

## Try it

You need Rust 1.92 or newer and a few system packages.

| Distribution | Install what you need |
|---|---|
| Fedora | `sudo dnf install gcc cargo rustc pkgconf-pkg-config wayland-devel libxkbcommon-devel` |
| Debian 13 | `sudo apt install gcc libc6-dev pkg-config libwayland-dev libxkbcommon-dev`, then Rust from backports (below) |
| Arch | `sudo pacman -S gcc pkgconf wayland libxkbcommon rust` |
| openSUSE Tumbleweed | `sudo zypper install gcc pkg-config wayland-devel libxkbcommon-devel cargo rust` |
| Void | `sudo xbps-install gcc pkg-config wayland-devel libxkbcommon-devel cargo rust` |
| Alpine | `sudo apk add build-base pkgconf wayland-dev libxkbcommon-dev cargo rust` |

Debian 13's own Rust is too old. Add the backports source once, then install
from it:

    echo 'deb http://deb.debian.org/debian trixie-backports main' | sudo tee /etc/apt/sources.list.d/backports.list
    sudo apt update
    sudo apt install -t trixie-backports rustc cargo

Then, inside a Wayland session:

    cargo run --release -p pewter-gallery

It opens as an ordinary window and changes nothing on your system.

### Where it has been checked

On all six distributions above, in clean containers, Pewter builds, passes its
tests, and its gallery passes the mouse, keyboard and screen reader test in a
compositor with no screen. Void does not use systemd, and Alpine uses the musl C
library. None of this is a test on real hardware or a real desktop session.

To repeat one (needs podman):

    tests/distros/run.sh debian

Other distributions should work if they have the same libraries, but have not
been tried.

## Testing

    cargo test                  # logic: looks, colors, slider arithmetic
    tests/gallery/run.sh        # uses the gallery by mouse, keyboard and screen reader
    tests/pictures/run.sh       # checks that controls still look the same
    tests/distros/run.sh NAME   # all of the above, on another distribution
    spikes/toolkit/run.sh       # layer-shell bar, popup, input method, drag and drop

The two scripts start their own compositor with no screen, so your desktop is
left alone. The top of each script lists the packages it needs.

## What is where

| Folder | Contents |
|---|---|
| `crates/pewter-theme` | Looks, colors, sizes |
| `crates/pewter-ui` | The controls |
| `crates/apps/gallery` | The gallery |
| `data/` | Looks, icons, wallpapers, fonts, logo |
| `docs/` | Plan, decision records, and learning pages |
| `spikes/` | Throwaway experiments kept as tests |
| `tests/` | End to end tests |
| `vendor/` | Patched copies of three libraries, each with a note saying why |

Pewter makes [no network connections](docs/network.md).

## License

Code is GPL-3.0-or-later ([LICENSE](LICENSE)). Art is CC-BY-SA-4.0
([LICENSES/CC-BY-SA-4.0.txt](LICENSES/CC-BY-SA-4.0.txt)). The fonts in
`data/fonts/` are under the SIL Open Font License, with a copy beside them.
Borrowed code is listed in [CREDITS.md](CREDITS.md).
