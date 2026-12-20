#!/bin/sh
# Everything that must hold before a step is called done: the version is stated the same everywhere and
# is in the change log, the page's types are those of the
# program's answers, the page builds (which type-checks it against them), the code is formatted
# (Prettier for the page, rustfmt for the program), the program builds with no warnings and clippy
# has nothing to say, the documentation is whole (everything public says what it is, and every link
# in it leads somewhere), every test passes, and Gulliver's own check and each example's tests pass on
# the two examples, Corner Clinic and Northvale.
#
# To format before checking: `cargo fmt`, and `npm run format` in web/. Only the bench's own crates are held to
# rustfmt here: Gulliver, beside it, is somebody else's to format.
# Run from anywhere. Needs cargo-deny (`cargo install cargo-deny`), which reads the licences, and Gulliver's own
# program, 0.16.3 or later, on the path or named by GULLIVER: it fetches PHASe, which the examples and so the
# tests read, and checks the examples. The README says how to install it.
set -eu
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$1"; }

step "the version, stated once and in the change log"
tools/version.sh

gulliver=${GULLIVER:-gulliver}
if "$gulliver" fetch --help > /dev/null 2>&1; then
  step "PHASe, fetched at the version the examples state (the network is used only if it is not here yet)"
  for example in corner-clinic northvale; do (cd "examples/$example" && "$gulliver" fetch > /dev/null); done
else
  gulliver=
  printf '\nNo `gulliver` that can fetch is on the path (0.16.3 or later). The tests need PHASe fetched already.\n'
fi

step "the licences: the topic written from the lock files, and none that is not allowed"
node tools/licences.mjs --check
cargo deny check licenses sources bans

step "the page's types, written from the program's answers"
tools/page-types.sh

step "the page"
tools/build-web.sh

step "the page's code, as Prettier writes it"
(cd web && npm run --silent format:check)

step "the program's code, as rustfmt writes it"
cargo fmt --check -p bench-core -p bench-view -p gulliver-bench

step "the program, with no warnings"
RUSTFLAGS="-D warnings" cargo build -j 4 --workspace

step "clippy, with nothing to say"
cargo clippy -j 4 --workspace --all-targets -- -D warnings

step "the documentation, whole"
RUSTDOCFLAGS="-D warnings" cargo doc -j 4 --workspace --no-deps --document-private-items --quiet

step "the tests"
RUSTFLAGS="-D warnings" cargo test -j 4 --workspace --no-fail-fast

step "the examples, by Gulliver itself"
if [ -n "$gulliver" ]; then
  (cd examples/corner-clinic && "$gulliver" check @corner-clinic > /dev/null && "$gulliver" test @corner-clinic --tests tests --format text | tail -1)
  (cd examples/northvale && for id in today home-first hospital-led do-minimum; do "$gulliver" check "@northvale-$id" > /dev/null; done && "$gulliver" test @northvale-home-first --tests tests --format text | tail -1)
else
  echo "skipped: no gulliver program"
fi

printf '\nAll of it holds.\n'
