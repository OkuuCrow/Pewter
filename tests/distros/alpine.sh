# Packages for Alpine Linux, an independent distribution built on a different
# C library (musl).
IMAGE=docker.io/library/alpine:edge
install_build() {
    apk add -q build-base pkgconf wayland-dev libxkbcommon-dev cargo rust rust-clippy
}
install_test() {
    apk add -q bash sway grim wtype at-spi2-core py3-gobject3 dbus mesa-dri-gallium coreutils \
        gsettings-desktop-schemas
}
