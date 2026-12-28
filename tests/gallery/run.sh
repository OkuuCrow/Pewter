#!/bin/bash
# Runs check.py against the gallery in a Sway with no screen, on its own D-Bus
# and runtime folder, so your desktop is not touched. The packages it needs on
# each distribution are listed in tests/distros/.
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
        timeout 300 dbus-run-session -- "$here/run.sh" --inside
    status=$?
    echo "Logs and a screenshot are in $work"
    exit "$status"
fi

printf 'output HEADLESS-1 resolution 1200x1040\ndefault_border none\n' > "$WORK/sway.conf"
sway -c "$WORK/sway.conf" > "$WORK/sway.log" 2>&1 &
# A busy machine can take much longer than usual to start, so wait for it.
for _ in $(seq 120); do
    ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock > /dev/null 2>&1 && break
    sleep 0.5
done
if ! ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock > /dev/null 2>&1; then
    echo "Sway did not start:" >&2
    cat "$WORK/sway.log" >&2
    exit 1
fi
export WAYLAND_DISPLAY=$(cd "$XDG_RUNTIME_DIR" && ls wayland-* | grep -v lock | head -1)
export SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock)

# Distributions put the accessibility services in different folders.
find_service() {
    for folder in /usr/libexec /usr/lib /usr/lib/at-spi2-core /usr/libexec/at-spi2; do
        if [ -x "$folder/$1" ]; then
            echo "$folder/$1"
            return
        fi
    done
    echo "cannot find $1" >&2
}

# Start the accessibility services and say a screen reader may want the tree.
"$(find_service at-spi-bus-launcher)" --launch-immediately > "$WORK/atspi.log" 2>&1 &
sleep 1
"$(find_service at-spi2-registryd)" --use-gnome-session >> "$WORK/atspi.log" 2>&1 &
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
pointer="$root/spikes/toolkit/pointer/target/debug/spike-pointer"
python3 -I "$here/check.py" "$pointer"
status=$?
grim "$WORK/gallery.png"

# Again, right to left, for the keys and clicks that turn around.
kill "$gallery"
"$root/target/debug/pewter-gallery" 1 rtl > "$WORK/gallery-rtl.log" 2>&1 &
gallery=$!
python3 -I "$here/check.py" "$pointer" rtl || status=1
kill "$gallery" "$keyboard"
swaymsg exit > /dev/null 2>&1
# Show what went wrong, for runs where the files cannot be opened afterwards.
if [ "$status" != 0 ]; then
    for log in sway gallery atspi; do
        echo "---- $log.log"
        tail -n 15 "$WORK/$log.log"
    done
fi
exit "$status"
