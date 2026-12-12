#!/bin/sh
# Builds the page (web/, TypeScript and React) into web/dist, which is compiled into the program: the window shows it
# and `gulliver-bench serve` gives it to a browser. Run it before `cargo build` on a fresh checkout, and again whenever web/ changes. Needs Node 20 or later.
set -eu
cd "$(dirname "$0")/../web"
[ -d node_modules ] || npm install --silent --no-audit --no-fund
npm run --silent build
