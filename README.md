# Pewter

A desktop environment for Linux, inspired by classic desktops of the 90s, built
on Wayland.

**It is not usable yet.** Work is at milestone 0 (foundation): there is no
compositor and nothing to log in to. [docs/PLAN.md](docs/PLAN.md) shows what is
done and what is not. 

## Building

You need stable Rust and a few system packages. On Fedora:

    sudo dnf install cargo rustc gcc pkgconf-pkg-config wayland-devel \
        libxkbcommon-devel
    cargo test

To see the controls so far in all four looks, in a normal window:

    cargo run -p pewter-gallery

On a Fedora system where you would rather not install development packages, do
both inside a toolbox (`toolbox create`, then `toolbox enter`).

## License

Code is GPL-3.0-or-later ([LICENSE](LICENSE)). Art is CC-BY-SA-4.0
([LICENSES/CC-BY-SA-4.0.txt](LICENSES/CC-BY-SA-4.0.txt)). The fonts in
`data/fonts/` are under the SIL Open Font License, with a copy beside them.
