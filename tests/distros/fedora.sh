# Packages for Fedora. "build" is all you need to build and run Pewter.
IMAGE=registry.fedoraproject.org/fedora:45
install_build() {
    dnf install -y -q gcc cargo rustc clippy pkgconf-pkg-config wayland-devel libxkbcommon-devel
}
install_test() {
    dnf install -y -q sway grim wtype at-spi2-core python3-gobject dbus-daemon mesa-dri-drivers
}
