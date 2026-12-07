#!/bin/sh
# Writes web/src/answers.ts, the page's types, from the Rust structs the bench's commands answer with, then formats it
# as the rest of the page's code is formatted. Run it after changing what a command answers; tools/check.sh runs it
# first, so a check that passes leaves the file as the program would write it. Needs Node 20 or later.
set -eu
cd "$(dirname "$0")/.."
cargo run --quiet -j 4 -p bench-core --bin page-types
cd web
[ -d node_modules ] || npm install --silent --no-audit --no-fund
npx prettier --log-level warn --write src/answers.ts
