#!/bin/bash
# Picture tests: draws the gallery (first page at four scales, second and third
# at one) and compares each picture with the saved one, so a change in how a control looks cannot slip by unnoticed.
#
#   tests/pictures/run.sh            compare
#   tests/pictures/run.sh --update   save new pictures after a deliberate change
#
# Run it in the same kind of toolbox as tests/gallery, plus ImageMagick. Always
# look at the new pictures before committing them.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
# The gallery's window size at 100%. It must match crates/apps/gallery.
WIDTH=1200
HEIGHT=1040

# Takes one picture. Runs inside its own D-Bus session.
if [ "${1:-}" = "--shoot" ]; then
    scale=$2
    picture=$3
    percent=$4
    page=${5:-1}
    way=${6:-ltr}
    printf 'output HEADLESS-1 resolution %dx%d scale %s\ndefault_border none\n' \
        $((WIDTH * percent / 100)) $((HEIGHT * percent / 100)) "$scale" > "$WORK/sway.conf"
    sway -c "$WORK/sway.conf" > "$WORK/sway.log" 2>&1 &
    for _ in $(seq 120); do
        ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock > /dev/null 2>&1 && break
        sleep 0.5
    done
    export WAYLAND_DISPLAY=$(cd "$XDG_RUNTIME_DIR" && ls wayland-* | grep -v lock | head -1)
    export SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock)
    "$root/target/release/pewter-gallery" "$page" "$way" still > "$WORK/gallery.log" 2>&1 &
    gallery=$!
    # Keep taking pictures until two in a row are the same: drawing is done.
    sleep 2
    for _ in $(seq 30); do
        grim "$WORK/before.png"
        sleep 1
        grim "$picture"
        cmp -s "$WORK/before.png" "$picture" && break
    done
    kill "$gallery"
    swaymsg exit > /dev/null 2>&1
    exit 0
fi

update=${1:-}
cargo build -q --release --manifest-path "$root/Cargo.toml" -p pewter-gallery || exit 1
results=$(mktemp -d)
failed=0
# Takes one picture and compares it with the saved one, or saves it.
check() {
    name=$1
    percent=$2
    page=$3
    way=${4:-ltr}
    scale=$(printf '%d.%02d' $((percent / 100)) $((percent % 100)))
    work=$(mktemp -d)
    mkdir -m700 "$work/run"
    new="$results/$name.png"
    env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$work/run" \
        XDG_CONFIG_HOME="$work" WORK="$work" WLR_BACKENDS=headless \
        WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
        timeout 120 dbus-run-session -- "$here/run.sh" --shoot "$scale" "$new" "$percent" "$page" "$way" \
        > "$work/shoot.log" 2>&1
    expected="$here/expected/$name.png"
    if [ "$update" = "--update" ]; then
        cp "$new" "$expected" && echo "SAVED $name"
        return
    fi
    # AE counts the pixels that differ.
    different=$(magick compare -metric AE "$expected" "$new" "$results/diff-$name.png" 2>&1)
    if [ "${different%% *}" = "0" ]; then
        echo "PASS  $name"
    else
        echo "FAIL  $name: $different pixels differ"
        failed=1
    fi
}

for percent in 100 125 150 200; do
    check "gallery-$percent" "$percent" 1
done
check second-100 100 2
check third-100 100 3
check right-to-left-100 100 1 rtl
check right-to-left-second-100 100 2 rtl
check right-to-left-third-100 100 3 rtl
echo "New pictures and differences are in $results"
exit "$failed"
