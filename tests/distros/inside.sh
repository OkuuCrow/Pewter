# The part of run.sh that happens inside the container. Written for plain sh,
# because not every distribution starts out with bash.
set -eu
. "/source/tests/distros/$1.sh"

echo "== installing packages"
install_build
install_test

# Work on a copy, leaving out anything already built on the host.
mkdir -p /work
cd /source
tar --exclude=target -cf - . | tar -xf - -C /work
cd /work

echo "== $(. /etc/os-release && echo "$PRETTY_NAME"), $(rustc --version)"
cargo build -q --locked
echo "STEP build ok"
cargo clippy -q --locked --all-targets -- -D warnings
echo "STEP lint ok"
cargo test -q --locked
echo "STEP tests ok"
bash tests/gallery/run.sh
echo "STEP gallery ok"
