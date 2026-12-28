#!/bin/bash
# Repeats the toolkit test from docs/decisions/0001-toolkit.md. It starts Sway
# with no screen, on its own D-Bus and runtime folder, so your desktop is not
# touched. Run it inside a Fedora toolbox that has these packages:
#   sway grim wtype fcitx5 fcitx5-chinese-addons at-spi2-core python3-gobject
#   dbus-daemon mesa-dri-drivers
set -u
here=$(cd "$(dirname "$0")" && pwd)

if [ "${1:-}" != "--inside" ]; then
    (cd "$here" && cargo build -q) || exit 1
    (cd "$here/pointer" && cargo build -q) || exit 1
    work=$(mktemp -d)
    mkdir -m700 "$work/run"
    env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$work/run" \
        XDG_CONFIG_HOME="$work" WORK="$work" WLR_BACKENDS=headless \
        WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
        timeout 120 dbus-run-session -- "$here/run.sh" --inside
    status=$?
    echo "Logs and screenshots are in $work"
    exit $status
fi

printf 'output HEADLESS-1 resolution 800x600\nfor_window [title=".*"] floating enable, border none\n' > "$WORK/sway.conf"
sway -c "$WORK/sway.conf" > "$WORK/sway.log" 2>&1 &
sleep 2
export SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock)
export WAYLAND_DISPLAY=$(cd "$XDG_RUNTIME_DIR" && ls wayland-* | grep -v lock | head -1)

# Accessibility and the Chinese input method, started by hand (no systemd here).
/usr/libexec/at-spi-bus-launcher --launch-immediately &
sleep 1
/usr/libexec/at-spi2-registryd --use-gnome-session &
sleep 1
dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus \
    org.freedesktop.DBus.Properties.Set string:org.a11y.Status string:IsEnabled \
    variant:boolean:true > /dev/null
mkdir -p "$WORK/fcitx5"
printf '[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM=pinyin\n\n[Groups/0/Items/0]\nName=keyboard-us\n\n[Groups/0/Items/1]\nName=pinyin\n\n[GroupOrder]\n0=Default\n' > "$WORK/fcitx5/profile"
fcitx5 -d > "$WORK/fcitx.log" 2>&1

# A keyboard and a mouse that stay connected for the whole test.
wtype -s 90000 -k Shift_L &
mkfifo "$WORK/mouse"
"$here/pointer/target/debug/spike-pointer" < "$WORK/mouse" &
exec 3> "$WORK/mouse"
mouse() { printf '%s\n' "$@" "wait 100" >&3; sleep 1; }
click() { mouse "move $1 $2" "wait 200" down "wait 80" up; }

sleep 1
"$here/target/debug/toolkit-spike" > "$WORK/app.log" 2> "$WORK/app.err" &
app=$!
sleep 3
swaymsg '[title="^source$"] move absolute position 0 100' > /dev/null
swaymsg '[title="^target$"] move absolute position 400 100' > /dev/null

failed=0
check() { # check "name" "text the app should have printed"
    if grep -qF "$2" "$WORK/app.log"; then echo "PASS  $1"; else echo "FAIL  $1"; failed=1; fi
}

python3 "$here/a11y.py" > "$WORK/a11y.log" 2>&1
sleep 1
check "screen reader can find and press a named button" "EVENT menu-opened"
grim "$WORK/menu.png"
click 40 45
check "layer-shell bar and popup menu" "EVENT menu-item-chosen"
click 700 500

click 150 12
fcitx5-remote -s pinyin
fcitx5-remote -o
wtype -s 400 -d 200 nihao
wtype -s 300 " "
sleep 1
check "input method types into the bar" "EVENT typed [你好]"
fcitx5-remote -c

mouse "move 200 195" "wait 200" down "wait 100" "move 215 200" "wait 200" \
    "move 300 205" "wait 200" "move 500 200" "wait 300" "move 600 200" "wait 300" up
sleep 2
check "drag and drop between two windows" "EVENT dropped [hello from the source window]"
grim "$WORK/end.png"

exec 3>&-
kill $app
pkill -x fcitx5
swaymsg exit > /dev/null 2>&1
exit $failed
