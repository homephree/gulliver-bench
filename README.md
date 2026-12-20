# Gulliver Bench

One desktop program for working on [Gulliver](../gulliver) schemas and models: look at them as pictures and as text, change them
in variants, compare and share those variants, and let an agent help within your own changes.

Every step of the build is done (DESIGN.md §12, B0 to B8). The program opens a project and lists its library by package;
shows any schema or model as text, as a table and in ten pictures, folding one that is too large to read; keeps every
change in a variant that is shared, compacted, compared and adopted into common under common's tests; reads a model as a
story and keeps documents that point at it; and lets an agent work within one person's changes. All of it from its window,
from the command line, to an agent and to a browser.

- [DESIGN.md](DESIGN.md): the design. §12 is the order of building and what each step built, with its limits; §13 is what
  the owner decided.
- [CHANGELOG.md](CHANGELOG.md): what each version changed.
- [docs/PROPOSAL.md](docs/PROPOSAL.md): the owner's proposal it is worked out from, as written.
- [docs/QUERY-VIEWS.md](docs/QUERY-VIEWS.md): the design of the next phase, views made by asking. Not begun.
- [docs/SERVING.md](docs/SERVING.md) and [docs/HOSTING.md](docs/HOSTING.md): the bench in a browser. A codespace for each
  person is built; the options on GitHub, AWS, Google Cloud and Azure are designed, and not built.
- [docs/PUBLISHING.md](docs/PUBLISHING.md): the plan to make this repository one that can be made public. Not begun.

The guide is in the program, behind **?**, and begins with what the program is and how to install it. Its topics are the
files in `crates/bench-core/guide/`.

## To hand to someone

```bash
tools/package.sh                                            # what to install, for the system this is run on
```

It makes, in `target/release/bundle/`: on macOS an application and a disk image; on Windows an installer; on Linux a
`.deb` and an `.rpm`. The page is compiled into the program, so what is installed needs nothing of this checkout.
`.github/workflows/package.yml` does the same on all three systems, when it is run by hand on GitHub, and keeps what
each made with the run. `.github/workflows/codespace.yml`, also run by hand, makes the machine a codespace runs a
project on (`codespace/`, and the guide's topic *In a codespace*).

What is made is **not signed** with a developer's name, so each system asks before opening it the first time; the
guide's topic *Installing the program* says what a person then does. The program carries no project: hand the folder
of one with it, or have them open their own.

## Two projects to try

- [examples/corner-clinic](examples/corner-clinic): small, about two dozen things. What the tests run on, and what to
  open first.
- [examples/northvale](examples/northvale): large. A health and care system, the change proposed to it, and a board
  paper in eight texts. Its largest model opens folded.

Both are written in PHASe, read from a checkout beside this repository (`../phase`).

## Build and run it

Needs Rust 1.97 or later, Node 20 or later, and two checkouts beside this one: Gulliver (`../gulliver`) and PHASe
(`../phase`). Gulliver is built into the program; PHASe is what the examples and the tests are written in.

```bash
tools/build-web.sh                                          # the page, into web/dist: first, and after changing web/
cargo build
target/debug/gulliver-bench examples/corner-clinic          # the window, on the small example
target/debug/gulliver-bench help                            # the other ways in, and every command
tools/install.sh                                            # the program, into ~/.cargo/bin, for your terminal
cargo fmt --all && (cd web && npm run format)               # format the code, before the check
tools/page-types.sh                                         # after changing what a command answers: the page's types, from the Rust
tools/check.sh                                              # everything that must hold
```

It follows two earlier programs, which stay where they are and are drawn on step by step (DESIGN.md §11):

- `../gulliver-expert`: the bench for schema and model designers (retired checkout; its work continued in the next).
- `../gulliver-explorer`: the storyteller and its server, with Expert merged in under `expert/`.
