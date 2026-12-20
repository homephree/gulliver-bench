# Gulliver Bench

Gulliver Bench is a desktop program for working on the schemas and models that
[Gulliver](https://github.com/homephree/gulliver) checks: models of how an organisation works, kept as plain files.
It shows a model as text, as a table and as pictures, and keeps every change you make in a **variant** that you can
compare, share and, when it passes the tests, adopt. The same program answers from its window, from a terminal, to
an agent and to a browser on your machine.

![Corner Clinic, the small example, as the bench draws its map](docs/pictures/corner-clinic-map.svg)

*The map of Corner Clinic, the small example: who is served, what they need, what is proposed, and what does the
work. Drawn by `gulliver-bench render`.*

It is licensed under the Apache License 2.0 ([LICENSE](LICENSE)). [NOTICE](NOTICE) says what it is built with.
One person maintains it. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it, and [SECURITY.md](SECURITY.md)
how to report a fault that matters for safety.

## Install it

**There is no release to download yet.** Until there is, the program is built from this repository, which takes
Rust, Node and a few minutes: see [Build and run it](#build-and-run-it). In short:

```bash
git clone https://github.com/homephree/gulliver-bench
```

```bash
cd gulliver-bench/web && npm install && npm run build
```

```bash
cd gulliver-bench && cargo install --path crates/gulliver-bench --locked
```

That puts one program, `gulliver-bench`, on your path. The guide's topic *Installing the program* says what a
packaged copy is and how each system opens it the first time.

## The first five minutes

The repository has a small project to try, **Corner Clinic**: an invented clinic of about two dozen things.

1. **Fetch what it is written in.** The example is written in [PHASe](https://github.com/homephree/phase), which it
   reads from PHASe's own repository. That is fetched once, by Gulliver's own program:

   ```bash
   cargo install --git https://github.com/homephree/gulliver --tag v0.17.3 --locked
   ```

   ```bash
   cd gulliver-bench/examples/corner-clinic && gulliver fetch
   ```

2. **Open it.** From the top of the repository:

   ```bash
   gulliver-bench examples/corner-clinic
   ```

3. **Look.** The **Library**, on the left, lists the model `corner-clinic`. Open it, and choose a view: the text,
   the table, or a picture such as the **Map**. Click a thing to see what it is and what it is linked to.
4. **Change something.** Choose **New variant…**, give it a name, and **Edit**. Whatever you change is kept in your
   own folder of the project, `changes/<you>/`, and common stays as it was. **Changes** lists what you did, and
   **Compare** sets your variant beside common.
5. **Read the guide.** **?** opens it. It begins with what the program is, and has a topic for each thing above:
   *Views*, *The map*, *Variants and your changes*, *Editing*, *Comparing*, *Sharing a variant*.

Without the window, the same things are commands. `gulliver-bench help` lists them:

```bash
gulliver-bench call library --project examples/corner-clinic
```

```bash
gulliver-bench render model:@corner-clinic map --project examples/corner-clinic --out map.svg
```

There is a large example too, [examples/northvale](examples/northvale): a health and care system, the change
proposed to it, and a board paper in eight texts. It needs `gulliver fetch` in its own folder first.

## Build and run it

The guide's topic *Licences* lists every package the program is built from, and its licence.

### What it needs

| | |
|---|---|
| Rust 1.97 or later | <https://rustup.rs> |
| Node 20 or later | <https://nodejs.org> |
| On Linux, the libraries Tauri names | <https://tauri.app/start/prerequisites/> |
| On Windows, Microsoft's C++ build tools and WebView2 | the same page |
| git | cargo fetches Gulliver with it, and `gulliver fetch` fetches PHASe |
| Gulliver's own program, `gulliver`, 0.16.3 or later | only to open the examples and run the tests: it fetches PHASe |

**No other checkout is needed.** Gulliver is built into the program, and cargo fetches it from its own repository
at the version `crates/bench-core/Cargo.toml` states. PHASe, which the two examples are written in, is fetched by
Gulliver's own program at the version each example states.

```bash
git clone https://github.com/homephree/gulliver-bench
```

### By hand, on any system

The scripts in `tools/` are shell scripts, for macOS and Linux. Each is a few commands, given here so that nothing
needs a script: on Windows, run them in PowerShell or a command prompt from the folder shown.

```bash
cd gulliver-bench/web
npm install                       # once, and after web/package.json changes
npm run build                     # the page, into web/dist. First, and after changing web/

cd ..
cargo build                       # the program, with the page compiled in: target/debug/gulliver-bench
cargo run -p gulliver-bench -- examples/corner-clinic          # the window, on the small example
cargo run -p gulliver-bench -- help                            # the other ways in, and every command
cargo install --path crates/gulliver-bench --locked            # the program, onto your path
```

The page must be built before the program, because the program carries it. If the window opens empty, that is the
step that was missed.

To package it as something to install, from `gulliver-bench/crates/gulliver-bench`, after building the page:

```bash
../../web/node_modules/.bin/tauri build                        # on Windows: ..\..\web\node_modules\.bin\tauri build
```

### Gulliver's own program, and fetching

Building the bench does not need the `gulliver` program: Gulliver is compiled in. **Opening either example, and
running the tests, does**, because both examples read PHASe from its repository
(`phase: {github: homephree/phase, version: v0.13.0}` in each `gulliver.yaml`), and it is `gulliver` that fetches.

Install it, at the version the bench is built against (the tag in `crates/bench-core/Cargo.toml`):

```bash
cargo install --git https://github.com/homephree/gulliver --tag v0.17.3 --locked
```

Then, once on each machine, in each example you mean to open:

```bash
cd gulliver-bench/examples/corner-clinic
gulliver fetch
```

```bash
cd gulliver-bench/examples/northvale
gulliver fetch
```

- **What it does.** It runs your own `git` to copy PHASe at that version into a cache on your machine
  (`~/Library/Caches/gulliver`, `~/.cache/gulliver` or `%LOCALAPPDATA%\gulliver`; `GULLIVER_CACHE` names another).
  The copy is shared by every project at that version and is never changed. Nothing else uses the network.
- **`gulliver.lock`**, beside each `gulliver.yaml`, holds the commit that version is. It is committed, so everyone
  reads the same files. `gulliver fetch --update` moves it when a version is changed.
- **If it has not been run**, the bench says so when the project is opened:
  `source "phase" … has not been fetched: run gulliver fetch`. The tests fail with the same words.
- **The bench does not fetch.** It has no git functions and writes nowhere but a person's changes and shared
  variants (DESIGN.md §8), so fetching stays a command a person runs.
- The same holds for a project of your own whose library names a repository. `gulliver doc library` says the rest.

### Working on Gulliver, or PHASe, and the bench together

Neither needs a change to a committed file.

- **A Gulliver of your own.** Put this in `.cargo/config.toml` at the top of this repository (it is not committed),
  with the path to your checkout from the top of this repository:

  ```toml
  [patch."https://github.com/homephree/gulliver"]
  gulliver = { path = "../gulliver" }
  ```

- **A PHASe of your own.** Put a `gulliver.local.yaml` beside an example's `gulliver.yaml` (it is not committed):
  `sources: {phase: {path: ../../../phase}}`. Or set `GULLIVER_SOURCE_PHASE` to the folder, for one command.

### With the scripts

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

What `tools/check.sh` runs, for a system with no shell: `node tools/licences.mjs --check` and
`cargo deny check licenses sources bans` (needs `cargo install cargo-deny`); `gulliver fetch` in each example; `npm run build` and
`npm run format:check` in `web/`; `cargo fmt --check`; `cargo build --workspace`, `cargo clippy --workspace
--all-targets -- -D warnings` and `cargo test --workspace`, each with warnings as errors; `cargo doc --workspace
--no-deps --document-private-items`.

### To hand to someone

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

## The design, and where it stands

Every step of the first build is done (DESIGN.md §12, B0 to B8). The program opens a project and lists its library
by package; shows any schema or model as text, as a table and in ten pictures, folding one that is too large to
read; keeps every change in a variant that is shared, compacted, compared and adopted into common under common's
tests; reads a model as a story and keeps documents that point at it; and lets an agent work within one person's
changes.

- [DESIGN.md](DESIGN.md): the design. §12 is the order of building and what each step built, with its limits; §13
  is what the owner decided.
- [CHANGELOG.md](CHANGELOG.md): what each version changed.
- [docs/PROPOSAL.md](docs/PROPOSAL.md): the owner's proposal it is worked out from, as written.
- [docs/QUERY-VIEWS.md](docs/QUERY-VIEWS.md): views made by asking.
- [docs/SERVING.md](docs/SERVING.md) and [docs/HOSTING.md](docs/HOSTING.md): the bench in a browser. A codespace
  for each person is built; the options on GitHub, AWS, Google Cloud and Azure are designed, and not built.
- [docs/PUBLISHING.md](docs/PUBLISHING.md): the plan to make this repository public, and how far it has got.
- [CLAUDE.md](CLAUDE.md): the notes an agent working on the code reads first.

The guide is in the program, behind **?**. Its topics are the files in `crates/bench-core/guide/`.

It follows two earlier programs, which stay where they are and are drawn on step by step (DESIGN.md §11):

- `../gulliver-expert`: the bench for schema and model designers (retired checkout; its work continued in the next).
- `../gulliver-explorer`: the storyteller and its server, with Expert merged in under `expert/`.
