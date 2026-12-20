#!/bin/sh
# Serves a project's page in a codespace, for the person whose codespace it is.
#
#   gulliver-bench-in-a-codespace [bench.yaml]
#
# A project's .devcontainer/devcontainer.json runs this each time the codespace starts
# (codespace/devcontainer.json is one to copy). The codespace passes the page on to the person's
# browser, behind their GitHub sign-in.
#
# The person is the codespace's GitHub account, so that each person's changes are in a folder of
# their own when they are pushed. Left to itself the program would take the machine's name for
# them, which is the same in every codespace.
set -eu

project="${1:-bench.yaml}"
port="${GULLIVER_BENCH_PORT:-8796}"
said="${TMPDIR:-/tmp}/gulliver-bench.log"

if [ -z "${GITHUB_USER:-}" ]; then
    echo "GITHUB_USER is not set: this is run in a codespace, which says whose it is." >&2
    exit 1
fi
if [ ! -f "$project" ]; then
    echo "There is no project file at $project." >&2
    exit 1
fi

# Started apart from this script, so it goes on when the command that ran the script has ended.
nohup setsid gulliver-bench serve "$project" --as "$GITHUB_USER" --port "$port" >"$said" 2>&1 &

# The script stays until the program has said where it is. A codespace stops whatever its start
# command has left only half started, so leaving at once loses the program.
waited=0
until [ -s "$said" ]; do
    if [ "$waited" -ge 30 ]; then
        echo "Gulliver Bench said nothing in 30 seconds; see $said." >&2
        exit 1
    fi
    sleep 1
    waited=$((waited + 1))
done
if ! grep -q ":$port" "$said"; then
    echo "Gulliver Bench did not start:" >&2
    cat "$said" >&2
    exit 1
fi
echo "Gulliver Bench is serving $project for $GITHUB_USER on port $port. What it says is in $said."
