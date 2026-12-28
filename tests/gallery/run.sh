#!/bin/bash
# Runs check.py against the gallery in a Sway with no screen, on its own D-Bus
# and runtime folder, so your desktop is not touched. Run it inside a Fedora
# toolbox that has these packages:
#   sway grim wtype at-spi2-core python3-gobject dbus-daemon mesa-dri-drivers
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)

if [ "${1:-}" != "--inside" ]; then
    cargo build -q --manifest-path "$root/Cargo.toml" -p pewter-gallery || exit 1
    cargo build -q --manifest-path "$root/spikes/toolkit/pointer/Cargo.toml" || exit 1
    work=$(mktemp -d)
    mkdir -m700 "$work/run"
    env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$work/run" \
        XDG_CONFIG_HOME="$work" WORK="$work" WLR_BACKENDS=headless \
        WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
        timeout 180 dbus-run-session -- "$here/run.sh" --inside
    status=$?
    echo "Logs and a screenshot are in $work"
    exit "$status"
fi

printf 'output HEADLESS-1 resolution 1200x760\ndefault_border none\n' > "$WORK/sway.conf"
sway -c "$WORK/sway.conf" > "$WORK/sway.log" 2>&1 &
sleep 2
export WAYLAND_DISPLAY=$(cd "$XDG_RUNTIME_DIR" && ls wayland-* | grep -v lock | head -1)
export SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock)

# Start the accessibility services and say a screen reader may want the tree.
/usr/libexec/at-spi-bus-launcher --launch-immediately > "$WORK/atspi.log" 2>&1 &
sleep 1
/usr/libexec/at-spi2-registryd --use-gnome-session >> "$WORK/atspi.log" 2>&1 &
sleep 1
dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus \
    org.freedesktop.DBus.Properties.Set string:org.a11y.Status string:IsEnabled \
    variant:boolean:true > /dev/null

# With no real keyboard, a window only has keyboard focus while some virtual
# keyboard exists. This one waits quietly for the whole test.
wtype -s 170000 -k Shift_L &
keyboard=$!

"$root/target/debug/pewter-gallery" > "$WORK/gallery.log" 2>&1 &
gallery=$!
sleep 4
python3 -I "$here/check.py" "$root/spikes/toolkit/pointer/target/debug/spike-pointer"
status=$?
grim "$WORK/gallery.png"
kill "$gallery" "$keyboard"
swaymsg exit > /dev/null 2>&1
exit "$status"
