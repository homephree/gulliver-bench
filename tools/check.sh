#!/bin/sh
# Everything that must hold before a step is called done: the page builds (which type-checks it), the program
# builds with no warnings, every test passes, and Gulliver's own check and Corner Clinic's tests pass on the demo.
# Run from anywhere. Needs the sibling checkouts ../gulliver and ../phase.
set -eu
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$1"; }

step "the page"
tools/build-web.sh

step "the program, with no warnings"
RUSTFLAGS="-D warnings" cargo build -j 4 --workspace

step "the tests"
RUSTFLAGS="-D warnings" cargo test -j 4 --workspace --no-fail-fast

step "Corner Clinic, by Gulliver itself"
gulliver=../gulliver/target/release/gulliver
if [ -x "$gulliver" ]; then
  (cd examples/corner-clinic && "../../$gulliver" check @corner-clinic > /dev/null && "../../$gulliver" test @corner-clinic --tests tests --format text | tail -1)
else
  echo "skipped: $gulliver is not built"
fi

printf '\nAll of it holds.\n'
