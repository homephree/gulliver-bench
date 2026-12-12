#!/bin/sh
# Builds the page, then installs the one program, gulliver-bench, into ~/.cargo/bin, for a terminal. The page is
# compiled into it, so the installed program needs nothing of this checkout. Extra arguments go to `cargo install`,
# for instance `--debug` for a quicker build. tools/package.sh makes what is installed as an application instead.
set -eu
cd "$(dirname "$0")/.."
tools/build-web.sh
cargo install --path crates/gulliver-bench --locked -j 4 "$@"
