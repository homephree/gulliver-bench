# Gulliver Bench

One desktop program for working on [Gulliver](../gulliver) schemas and models: look at them as pictures and as text, change them
in variants, compare and share those variants, and let an agent help within your own changes.

**Two steps are built**: the frame, and looking. The program opens a project, lists its library by package, draws any schema
or model in eleven views grouped by package, and shows what a selected thing is: its properties, the file that says each, and
its links. All of it from its window, from the command line and to an agent. Variants, changing things and the rest follow, a
step at a time.

- [DESIGN.md](DESIGN.md): the design. §12 is the order of building and what is built; §13 is what the owner decided.
- [docs/PROPOSAL.md](docs/PROPOSAL.md): the owner's proposal it is worked out from, as written.

## Run it

Needs Rust 1.97 or later, Node 20 or later, and two checkouts beside this one: Gulliver (`../gulliver`) and PHASe (`../phase`).

```bash
tools/build-web.sh                                          # the page, into web/dist: first, and after changing web/
cargo build
target/debug/gulliver-bench examples/corner-clinic          # the window, on the small demo project
target/debug/gulliver-bench help                            # the other ways in, and every command
cargo fmt --all && (cd web && npm run format)               # format the code, before the check
tools/page-types.sh                                         # after changing what a command answers: the page's types, from the Rust
tools/check.sh                                              # everything that must hold
```

The guide is in the program, behind **?**. Its topics are the files in `crates/bench-core/guide/`.

It follows two earlier programs, which stay where they are and are drawn on step by step (DESIGN.md §11):

- `../gulliver-expert`: the bench for schema and model designers (retired checkout; its work continued in the next).
- `../gulliver-explorer`: the storyteller and its server, with Expert merged in under `expert/`.
