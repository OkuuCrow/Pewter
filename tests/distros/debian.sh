# Packages for Debian 13. Its own Rust (1.85) is too old, so Rust comes from
# trixie-backports.
IMAGE=docker.io/library/debian:trixie
install_build() {
    echo 'deb http://deb.debian.org/debian trixie-backports main' \
        > /etc/apt/sources.list.d/backports.list
    apt-get update -qq
    apt-get install -y -qq gcc libc6-dev pkg-config libwayland-dev libxkbcommon-dev ca-certificates
    apt-get install -y -qq -t trixie-backports rustc cargo rust-clippy
}
install_test() {
    apt-get install -y -qq sway grim wtype at-spi2-core python3-gi gir1.2-atspi-2.0 \
        dbus dbus-bin libgl1-mesa-dri
}
