#!/bin/sh
# Says the bench's version, and fails if the three places that state it do not agree: the
# workspace's Cargo.toml, the window's tauri.conf.json and the page's package.json. With a version
# as its one argument, it writes that version into all three first. CLAUDE.md, "Versions", says
# when the version changes.
set -eu
cd "$(dirname "$0")/.."
cargo_file=Cargo.toml
window_file=crates/gulliver-bench/tauri.conf.json
page_file=web/package.json

if [ $# -eq 1 ]; then
  sed -i.old "s/^version = \".*\"/version = \"$1\"/" "$cargo_file"
  sed -i.old "s/^  \"version\": \".*\"/  \"version\": \"$1\"/" "$window_file" "$page_file"
  rm "$cargo_file.old" "$window_file.old" "$page_file.old"
  # The lock files follow: Cargo's when the program is next built, npm's here.
  (cd web && npm install --package-lock-only --silent --no-audit --no-fund)
fi

program=$(sed -n 's/^version = "\(.*\)"/\1/p' "$cargo_file")
window=$(sed -n 's/^  "version": "\(.*\)",*/\1/p' "$window_file")
page=$(sed -n 's/^  "version": "\(.*\)",*/\1/p' "$page_file")
if [ "$program" != "$window" ] || [ "$program" != "$page" ]; then
  echo "the version is stated three ways: $cargo_file $program, $window_file $window, $page_file $page" >&2
  exit 1
fi
if ! grep -q "^## $program " CHANGELOG.md; then
  echo "CHANGELOG.md has no entry for $program" >&2
  exit 1
fi
echo "$program"
