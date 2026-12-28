# Packages for Void Linux, an independent distribution that does not use systemd.
IMAGE=ghcr.io/void-linux/void-glibc-full:latest
install_build() {
    xbps-install -Syu -y xbps >/dev/null
    xbps-install -Syu -y >/dev/null
    xbps-install -y gcc pkg-config wayland-devel libxkbcommon-devel cargo rust >/dev/null
}
install_test() {
    xbps-install -y bash sway grim wtype at-spi2-core python3-gobject dbus mesa-dri >/dev/null
}
