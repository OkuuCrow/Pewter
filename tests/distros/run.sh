#!/bin/bash
# Builds and tests Pewter in a clean container of one distribution, so we know
# it works there and that the package lists are complete. Needs podman.
#
#   tests/distros/run.sh debian
#
# The names are the other .sh files in this folder. Your own system is not
# changed. Downloaded and compiled libraries are kept between runs.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
name=${1:?usage: run.sh DISTRIBUTION}

# shellcheck source=/dev/null
. "$here/$name.sh"

# Some distributions let Sway raise its own priority, and then it refuses to
# start at all unless the container allows that (SYS_NICE).
podman run --rm --init --cap-add SYS_NICE \
    -v "$root:/source:ro" --security-opt label=disable \
    -v "pewter-cargo-$name:/root/.cargo/registry" \
    -v "pewter-cargo-git-$name:/root/.cargo/git" \
    -v "pewter-target-$name:/work/target" \
    "$IMAGE" sh /source/tests/distros/inside.sh "$name"
