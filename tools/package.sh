#!/bin/sh
# Packages the program for the system this is run on, as something to install: on macOS an application and a disk
# image, on Windows an installer, on Linux a .deb and an .rpm. They are put in target/release/bundle/. The page is
# compiled into the program, so what is installed needs nothing of this checkout.
#
# Extra arguments go to `tauri build`: `--bundles app` for the macOS application alone; `-- -j 4` to build with four
# jobs. Needs what building needs (Rust, Node, and Gulliver's checkout beside this one) and, on Linux, the libraries
# Tauri names (https://tauri.app/start/prerequisites/). .github/workflows/package.yml does this on all three systems.
#
# The icons in crates/gulliver-bench/icons/ are made from icon.svg there: after changing it,
#   (cd crates/gulliver-bench && ../../web/node_modules/.bin/tauri icon icons/icon.svg -o icons)
# and keep only the sizes that were there before.
#
# What is made is not signed with anybody's name (on macOS it is signed ad hoc, so that it runs at all). The guide's
# topic on installing says what a person then has to do to open it.
set -eu
cd "$(dirname "$0")/.."
tools/build-web.sh
cd crates/gulliver-bench
../../web/node_modules/.bin/tauri build "$@"
