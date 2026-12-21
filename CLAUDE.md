# Gulliver Bench

One desktop program for working on Gulliver schemas and models in variants. Repository `homephree/gulliver-bench`.
Gulliver is used unchanged: cargo fetches it at the tag in `crates/bench-core/Cargo.toml`, and a checkout at `../gulliver` is
read only. The examples read PHASe through Gulliver's sources: `gulliver fetch` in each, once (README).

## Read first

- [DESIGN.md](DESIGN.md): the whole design. §12 the order of building (B0 to B8), §13 the decisions taken, §14 what
  is left out and where it is kept.
- [docs/PROPOSAL.md](docs/PROPOSAL.md): the owner's proposal, as written. Do not edit it.
- [docs/QUERY-VIEWS.md](docs/QUERY-VIEWS.md): the design of the phase after B8 (steps Q1 to Q4). Q1 to Q4 are built: its §12
  to §15 say what they are.
- [docs/SERVING.md](docs/SERVING.md) and [docs/HOSTING.md](docs/HOSTING.md): the bench served. A codespace for each person is
  built (SERVING.md §14). The owner decided on 2026-12-20 that the bench stays a desktop program for now; HOSTING.md is
  the design of the hosts (steps H1 to H8), and none of it is to be begun until told.
- [docs/PUBLISHING.md](docs/PUBLISHING.md): how the repository was made publishable (steps P1 to P8). Done:
  it is public, and 0.19.1 is its first release. `main` takes a pull request from anyone but the owner.

## Where the build stands (2026-12-12)

**B0, the frame, B1, looking, B2, changing, B2a, using it, B3, sharing and comparing, B4, compacting, B5, adopting, B6, text, B7, the agent, and B8, out, are built** (DESIGN.md §12, "What B0 built" to "What B8 built"). Every step of this phase is done; what was left out of it is in DESIGN.md §14.

- `crates/bench-view`: view data to ELK to SVG. Knows no Gulliver.
- `crates/bench-core`: the project file, Gulliver linked in (`kernel.rs` only), the library by package, the views
  (`views/`, `legend.rs`), what a selected thing says (`thing.rs`), the one table of commands, the guide.
- Changing (B2) in `bench-core`: `variant.rs` (a variant is a reading of the library: common, then `variants/V/`, then
  `changes/P/V/`), `change.rs` with `change/model.rs` and `change/schema.rs` (one operation becomes one numbered file of
  Gulliver YAML; first line `# who, when: what`, then `# broke:` lines for what the check newly found), `check.rs`,
  `offers.rs` (what the page's forms may offer). `Desk` in `commands.rs` keeps one kernel per person and variant.
  A change made looking at common goes into `draft`. The bench writes only under `changes/<person>/`.
- Using it (B2a) in `bench-core`: `views/text.rs` and `views/table.rs` (a target opens as text; `views` gives each view's
  `form`), `find.rs`,
  `setup.rs` (`survey` and `new-project`). `Bench::empty()` is a bench with no project open; `Command::needs_project`
  says which commands then answer. In the page: `Start.tsx`, `Find.tsx`, `Words.tsx`, and `remembered.ts`, which keeps
  how a person left the page in the window's own storage, never in the project.
- Sharing and comparing (B3) in `bench-core`: `share.rs` (a fold of `changes/P/V/` into `variants/V/`; what it would
  overrule is found by reading common, the shared variant, and the shared variant with the person's changes),
  `compare/` (below). In the page: `Compare.tsx`, and Share in `Changes.tsx`.
- Compacting (B4) in `bench-core`: `compact/mod.rs` (the command: what is to be replaced, the staging folder, the
  proof, the swap), `compact/model.rs` (a model's difference between two readings, written as parts by package),
  `compact/schema.rs` (a schema's files folded as Gulliver merges them), and `proof.rs` (every statement of every
  schema and model in two readings, compared; B5 uses it too). Nothing is replaced unless the proof finds no
  difference. `kernel.rs` gives things and links in an order of its own (`Seen::in_order`), so that the same model
  draws the same however its files are split. In the page: Compact in `Changes.tsx`.
- Adopting (B5) in `bench-core`: `adopt/mod.rs` (the command: tests, the plan of common's files, the staging
  folder, the two proofs, the write with a way back, the variant taken away), `adopt/model.rs` (a compacted part
  carried out on common's own model files), `adopt/schema.rs` (a compacted part as a file of common's), `tested.rs`
  (common's tests with the variant's in their place, run by Gulliver's own runner through `kernel::test`, each
  said to be added, changed or removed). **This is the only code that writes common's own files**, and it writes
  none outside the project folder. In the page: `Adopt.tsx`, in the Changes sheet.
- Text (B6) in `bench-core`: `views/text.rs` (the story, by the legend's bands or by package, each link a
  sentence), `texts/written.rs` (the story as Markdown), `texts/markdown.rs` (a document read: what each link and
  picture points at and on which line; its HTML, with nothing a person wrote run), `texts/mod.rs` (the `texts`
  folders and whose file stands, the four text commands, the check of links, the texts that mention a thing).
  `commands::call_in_parts` and `Part` answer any command in parts; `Bench::call_in_parts` is the way in, and
  `serve`'s `/parts/<command>`, `call --parts` and the window's channel all end there. In the page:
  `Document.tsx`, the Texts list in `Library.tsx`, `callInParts` in `bench.ts`.
- The agent (B7): `Command::reach` says how far a command reaches, and `mcp.rs` offers only what stays in the
  project and briefs the agent on connecting. `files.rs` has `read-file` and `write-file`: **the limit on
  writing by path is in `files::Place::of`**, and holds for every way in. `query.rs`, `digest.rs`, `check.rs`
  (`check`, and `Checked`, what a write is answered with) and `skills.rs` (compiled in from
  `crates/bench-core/skills/`, read as guide topics are). `Error::NotAllowed` is what a refused write is.
- Out (B8): `views/budget.rs` holds a picture to the budget (**the limits are `BUDGET` there, and nowhere else**):
  `view`'s `shut` not said lets the view choose, and a picture over the budget is folded or answered as tables.
  `serve.rs` gives the page compiled into the program (`Page`). `tools/package.sh` and
  `.github/workflows/package.yml` package it; the workflow is run by hand. `examples/northvale/` is the large
  example. `tests/guide.rs` holds the guide to the program as it is.
- Selecting (Q1, 0.13.0): `views/select.rs`. `view`'s `select` is a `Select` (a form, a query or a viewpoint), read
  once as `Chosen`, the ids kept, before any view: `Scene::everything` and `views::everything` give no more than was
  kept, so every view shows a selection with no code of its own. `views/rows.rs` is the one view that is only of a
  query (`Show::Rows`; the catalogue says `of_a_query`). `Kernel::through` and `Kernel::viewpoints` are Gulliver's
  viewpoints. `selectable` fills the page's `Filter.tsx`. `tests/selecting.rs`.
- Saved views (Q2, 0.14.0): `saved.rs`. A `<name>.view.yaml` holds what `view` is to be asked (`Written`); it is read
  back into a `views::Ask` to be checked, and `saved::filled` fills a call to `view` that names one. `layers.rs` is
  what texts and saved views share: three folders, the nearest file of a name stands. `share`, `adopt`, `check`,
  `changes` and `stamp` each carry saved views as they do texts. In the page: `Library.tsx` (Views), `Filter.tsx`
  (Keep), `picture.ts` (`asking`, `lookOf`). `tests/saving.rs`. Q3 (0.15.0) is the skill
  `skills/making-a-view.md`, and the `prompt` a saved view keeps, which the page shows. Q4 (0.16.0) is `ask.rs`:
  `ask` runs Claude Code (the `claude` program, or the one `GULLIVER_BENCH_ASKER` names) with the bench's own MCP
  face and only the tools that read and `save-view`; `asked` says how it is going; the page's **Ask** way in
  `Filter.tsx` polls it. The bench asks no model itself and keeps no key.
- What an element is (0.13.1): `change-class` and `rename` in `change/model.rs`, both a `retract` and a declaration
  in one part; `change/ids.rs` proposes ids (`suggest-id`) and finds an id other variants gave. A rename is
  recorded as `# was:` in its file (`Heading.was`), read by `Said::of` and paired by `Renamed` in
  `compare/comparison.rs`. `tests/identity.rs`.
- What became of a thing (0.6.0) is said one way and worked out in one place. `bench_view::Change` is the word:
  `added`, `changed`, `removed`. `compare/comparison.rs` has `Comparison`, every thing that differs between two
  versions of one target and what differs in each, made once by `Comparison::between` from what each version says
  (`compare/said.rs`). Everything that marks reads it: `compare/picture.rs` (a picture, in full or by signs),
  `compare/words.rs` (the text and the tables), `library::Contents::compared` (the list's signs), and `compare`
  itself (`compare/mod.rs`, with the checks). In `views/`: `beside.rs` reads the other version before the kernel
  moves on (`Desk` holds one kernel at a time), and `versions.rs` has what every `view` answer states: the variant
  it is of, what it is set against, and how much of the difference it shows (`Marking`: `full`, `signs`).
  A new view marks nothing by itself: give it a function in one of those two files and a `Marking`. The matrix
  is the one view not marked from the `Comparison`: a cell stands for no one thing, so `Grid::set_beside`
  (`views/matrix.rs`) sets it beside the same cell of the other version's grid. `thing` says the same of the one
  thing it describes (`ThingDetails::compared`).
- A refusal has a kind (`error.rs`: `ErrorKind`, `Refused`), which `serve` and the window send beside the
  sentence, `call` writes as JSON on standard error, and `mcp` gives as a tool result's structured content. The
  page goes by the kind and never by the words.
- `crates/gulliver-bench`: the one program: the window, `call`, `render`, `mcp` (`mcp.rs`), `serve` (`serve.rs`).
- `web/`: the page. It draws what commands answer; which views and controls there are comes from `views`.
  `App.tsx` is the start page or a project; `Workspace.tsx` is one open project and keeps what the person is looking
  at; `reading.ts`, `picture.ts`, `selection.ts` and `trail.ts` are the hooks that ask the bench for what that shows;
  `Bar.tsx`, `Library.tsx`, `Toolbar.tsx`, `Canvas.tsx`, `Properties.tsx` are its parts. The files stay flat in
  `web/src`: the test that the page names no view reads that folder only.
- `examples/corner-clinic`: the demo and test project, with a legend for its map.

## Run and check

```bash
tools/check.sh                                              # the page and its types, formatting, no warnings, clippy, every test, both examples by Gulliver
tools/page-types.sh                                         # after changing what a command answers: writes web/src/answers.ts from the Rust structs
cargo fmt --all && (cd web && npm run format)               # format the code: rustfmt for the program, Prettier for the page
tools/build-web.sh && cargo build -j 4                      # after changing web/, build the page before the program
tools/install.sh                                            # build the page, then install gulliver-bench into ~/.cargo/bin
target/debug/gulliver-bench examples/corner-clinic          # the window
target/debug/gulliver-bench serve examples/corner-clinic    # the same page at http://127.0.0.1:8796, for looking at it in a browser
target/debug/gulliver-bench call library --project examples/corner-clinic
target/debug/gulliver-bench render model:@corner-clinic map --project examples/corner-clinic > map.svg
```

Gulliver is linked from the checkout next door as it stands, so when that checkout is mid-change and does not compile,
neither does the bench. Do not change it: wait, or say so.

## How the code is written

The code is written for a person to read, review and own. On 2026-12-06 the owner read it and called its methods
"very ugly" and, in places, "unmaintainable": a hand-written HTTP server, one long function writing SVG, lines of 300
characters. Passing tests is not enough.

- **Formatted and linted, and the check says so.** rustfmt at its usual 100 columns, clippy with `-D warnings`, Prettier
  for the page. `tools/check.sh` fails on any of them. Do not add `#[allow(...)]` to get past clippy: fix what it found.
- **A library before a hand-written protocol or parser.** HTTP, JSON-RPC, command-line arguments, escaping.
- **Types before strings and tuples.** An error type, not `Result<_, String>`; a struct that serialises, not `json!`
  patched afterwards; an enum, not a `bool` or a name matched as text.
- **Short functions that do one thing**, with what a thing looks like decided apart from writing it out.
- **Names a programmer would use** in the code (request, triple, layout). Plain everyday words are for what people read.

The repair, in the order proposed to the owner. Each is a step: do not begin one until told.

1. Formatting and lint checks. **Done.**
2. Replace the hand-written server in `serve.rs` with a library, with honest status codes. **Done**, on `axum`.
3. An error type; answers as structs that serialise; the page's types generated from them. **Done.** `bench_core::Error`
   had five kinds then and has seven now (`ErrorKind`), and `serve.rs` gives each its status. Each command's answer is a struct beside the function that
   makes it, deriving `Serialize` and `ts_rs::TS`; `tools/page-types.sh` writes `web/src/answers.ts` from them, and no
   answer's shape is written by hand in the page. A new answer type needs `#[ts(export_to = "answers.ts")]`, and a new
   command a line in `crates/bench-core/src/bin/page-types.rs`. Left as they were: a command's **arguments** are still
   a table of names checked by hand and read out of JSON (step 6, with `mcp.rs`, which needs their schema), and
   schema-or-model is still a `schema: bool` passed about though `library::Kind` now exists (step 5).
4. Break up `draw::svg`: appearance decided first and tested, one function a shape, a builder that always escapes.
   **Done.** `bench-view/src/draw/look.rs` decides how each shape appears (`BoxLook`, `ContainerLook`, `LinkLook`, each
   with an `of`) and is tested as plain data; `draw.rs` only writes elements, with the `svg` crate, which escapes every
   attribute and text. A placed scene's shapes are structs (`PlacedBox`, `PlacedContainer`, `PlacedLink`, each on a
   `Frame`), and the theme's colours are `Tone::of(number)`. Tests read a picture with `roxmltree`, never by splitting
   its text. A new colour, dash or width goes in `look.rs` with a test; what the page and the tests read from a
   picture is listed at the top of `draw.rs`. `place.rs`'s `spread` and `scene` were split into their steps on 2026-12-12 (`apart`, `put`, `unroute`, `routed`); a
   point is still a pair of numbers there.
5. The views as one list, each view's function beside its catalogue row; enums for layout and direction, and
   `library::Kind` in place of the `schema: bool` flag. **Done.** `views.rs` is now `views/`: one module a view,
   each holding its row of the catalogue (a `View`, called `VIEW`) and the function that makes it, and `VIEWS` in
   `views/mod.rs` listing them. A new view is a module and a line in that list. What a person can set is typed in
   `views/controls.rs`: `Control` names each control, a view lists `Setting`s (each control where it starts), and
   `Settings::of` settles a call against them. `bench_view::Layout` and `Direction` are enums written as ELK names
   them; `library::Target` (a `Kind` and an id, read from `schema:@id`) is what the kernel and every command are
   handed. `views/reshape.rs` holds the ways of making one view's data from another's, `views/colour.rs` the
   colouring. A value a control cannot take is now refused by serde when the call is read, whatever the view.
6. `thing.rs` (the last `#[allow]`), and `clap` for `main.rs`. `mcp.rs` wants the same look as `serve.rs`; with it,
   each command's arguments as a struct that deserialises, so the tools' schemas say what each argument is. **Done.**
   - **Arguments.** What a command takes is a struct beside the command (`views::Ask`, `thing::Ask`, `guide::Ask`,
     `library::OfTarget`, `commands::Nothing`), deriving `Deserialize` with `deny_unknown_fields` and
     `schemars::JsonSchema`. `Command::run` reads it with serde; `Command::schema` gives its JSON Schema, and
     `commands`, the usage text and the agent's tools are all written from that schema. The words beside an argument
     are the doc comment on its field. A new argument is a field with a comment, and nothing else.
   - **The agent's face** is `crates/gulliver-bench/src/mcp.rs`, beside `serve.rs`, on the `rmcp` library: the bench
     says which tools there are and answers a call, and the library speaks the protocol. An agent must greet the
     program (`initialize`) before it asks, as the protocol says.
   - **The command line** is read by `clap` from `Cli` and `Form` in `main.rs`; `--help` is their doc comments, and
     ends with the bench's commands. `--project` and `--as` go anywhere. The five faults found on 2026-12-08 are put
     right and tested in `tests/program.rs`. A wrong command line ends with status 2, a refused call with 1.
   - **`thing.rs`** has no `#[allow]`: `Sources` reads what the library says and which file says it, and `About` is
     one thing with what was read of it, described as a class or as an element.
7. Documentation in rustdoc's shape, with `missing_docs` held by the check. **Done.** The workspace's `Cargo.toml`
   turns on `missing_docs`, and clippy's `missing_errors_doc` and `missing_panics_doc`, for all three crates;
   `tools/check.sh` makes every warning an error and builds the documentation with `cargo doc`, so an item that does
   not say what it is, or a link in a comment that leads nowhere, fails the check. `cargo doc --workspace --no-deps
   --document-private-items --open` reads it.

Done apart from the steps, at the owner's asking (2026-12-08): **the commands are an enum**, `bench_core::Command`.
`Bench::call` takes a `Command`, never a name; each way in reads the name it is handed once, with
`name.parse::<Command>()`, which fails with `Error::NoSuchCommand`. What a command is for, what it takes and what runs
it are each a `match` on the enum in `commands.rs`, so the compiler says where a new command is not yet answered for.
A new command is: a variant; an arm in `about`, `schema` and `run`, with a struct for what it takes; its example arguments in `tests/frame.rs`; a mention
in the guide. The page's `call` takes the generated type `Command`, so a name the bench has not is a type error there.

## Versions

The bench follows Semantic Versioning. Its public face is what someone outside the code depends on: the commands with
their arguments and answers, the command line, `bench.yaml`, and the files the bench writes (change files, `variant.yaml`).

- While it is 0.x: **minor** for a finished build step or anything that breaks that public face; **patch** for a fix or
  an addition that breaks nothing. 1.0.0 is the owner's to call.
- The version is stated in `Cargo.toml` (the workspace), `crates/gulliver-bench/tauri.conf.json` and `web/package.json`.
  `tools/version.sh X.Y.Z` writes all three; `tools/check.sh` fails if they disagree or `CHANGELOG.md` has no entry for it.
- Every commit that changes the public face or fixes a fault moves the version and adds to `CHANGELOG.md` in the same
  commit, saying plainly what is breaking. Work in progress inside a step does not: the step's last commit does.
- The `gulliver-bench` on the owner's path is the one `tools/install.sh` last installed, and says its own version. Run
  `tools/install.sh` when the version moves, so `gulliver-bench --version` in a terminal says the new one.

## Working rules

These come from the owner and hold until they say otherwise.

- **Do not start a step until told to.** Finishing one step is not permission to begin the next.
- **Commit at the end of every turn that changes files, without being asked, and push to `origin`.** (The owner asked for the
  remote and for a commit every turn on 2026-12-06.)
- **Start clean.** Code comes from `../gulliver-expert` and `../gulliver-explorer` only at the step that needs it, as DESIGN.md
  §11 says. Do not change those two repositories.
- **The bench writes in two places only**: `changes/<person>/`, and `variants/` on share or compact. Common's own files only on
  Adopt. `new-project` is the one other time: it writes `bench.yaml` and `gulliver.yaml`, only where they are not there. What everyone works from is called **common**, never main.
- **No git functions in the program** in this phase.
- **Nothing licensed goes in this repository.** Do not use the example schema in PHASe. Do not write into `../phase`. Corner
  Clinic, the demo and test project, is a small model in all of PHASe's core.
- **Names are plain and positive**: say what a thing is, in ordinary words.
- **React** for the page; everything that knows anything is Rust.
- **A feature is a command, a test and a guide topic.**
- Debug builds and tests with `-j 4`; long runs in the background.
