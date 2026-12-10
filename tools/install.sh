#!/bin/sh
# Builds the page, then installs the one program, gulliver-bench, into ~/.cargo/bin. The installed program still reads
# the page from this checkout's web/dist for `serve`, so keep the checkout where it is. Extra arguments go to
# `cargo install`, for instance `--debug` for a quicker build.
set -eu
cd "$(dirname "$0")/.."
tools/build-web.sh
cargo install --path crates/gulliver-bench --locked -j 4 "$@"
