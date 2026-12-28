# Packages for openSUSE Tumbleweed.
IMAGE=registry.opensuse.org/opensuse/tumbleweed:latest
install_build() {
    zypper -q --non-interactive install gcc pkg-config wayland-devel libxkbcommon-devel \
        cargo rust
}
install_test() {
    zypper -q --non-interactive install sway grim wtype at-spi2-core python3-gobject \
        typelib-1_0-Atspi-2_0 dbus-1 dbus-1-daemon dbus-1-tools Mesa-dri gawk
}
