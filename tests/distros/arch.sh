# Packages for Arch Linux.
IMAGE=docker.io/library/archlinux:latest
install_build() {
    pacman -Syu --noconfirm --needed --quiet gcc pkgconf wayland libxkbcommon rust
}
install_test() {
    pacman -S --noconfirm --needed --quiet sway grim wtype at-spi2-core python-gobject dbus mesa
}
