# Gulliver Bench: the design

**A design to work through, written 2026-12-06 and revised the same day with the owner's decisions (§13).** It is worked out from the owner's
proposal ([docs/PROPOSAL.md](docs/PROPOSAL.md)) and from what was learned building `gulliver-expert` and `gulliver-explorer`. Those
two repositories stay as they are; this one starts clean and takes from them only what §11 lists.

Where this design goes beyond the proposal, §13 records what the owner decided.

## 1. What it is

One desktop program for a person working on Gulliver schemas and models, alone or in a team that shares a folder.

A person opens a project and can:

- look at a schema or a model as a laid-out picture, grouped by package;
- select a thing and read its properties and its links in the properties pane;
- with **Edit** on, change a property, add a property, a class or an element, and link things;
- make a **variant**, and **compare** any two variants;
- **share** a variant with the project, and **compact** a variant's changes into a few tidy files;
- **adopt** a shared variant into what everyone works from, once its tests are met;
- read any model as a **text story**, and by editing that text make a Markdown document that links to the model;
- let Claude, or any other agent, read everything and change only that person's own changes.

Three ideas carry the whole design.

1. **Every change is in a variant.** What everyone works from, **common**, is never edited directly. A person who has not made
   a variant is working in their default one.
2. **A variant is a folder of files.** Yours is under your name. A shared one is in the project's `variants/` folder. Sharing
   moves files from the first to the second. There is no database and no hidden state.
3. **Every view has a picture and a text.** Both are made from the same data, so they cannot disagree. A text that someone edits
   becomes a document kept with the variant.

## 2. Words

| word | meaning |
|---|---|
| **project** | A directory with a project file. Everything below is inside it. |
| **project file** | `bench.yaml`: the project's title, where its Gulliver library is, where variants and people's changes are kept. |
| **library** | Gulliver's library file (`gulliver.yaml`): the schemas, models and tests that make up common. |
| **common** | What the library says, with nothing added: the agreed version, which may be a release candidate or the normative one. It changes only when a variant is adopted (§4.8). It is not called main, because in a repository every variant is on the main branch too. |
| **package** | Where a class sits in its schema (Gulliver's `package`; in PHASe, the concern). An element's package is its class's. |
| **variant** | A named set of changes on top of common: a folder of files read after common's. |
| **my changes** | A person's own folder, `changes/<person>/`, with one folder in it for each variant they are working on. |
| **shared variant** | A variant's folder in `variants/`, where everyone on the project reads it. |
| **change** | One edit, written as one small file in a variant. |
| **view** | A definition (what to select, how to lay it out) drawn from the model each time: as a picture or as text. |
| **text** | A Markdown file in a variant, whose links point at things in the model. |

## 3. The project

The project file is small and says where things are. Paths are relative to it.

```yaml
# bench.yaml
title: Corner Clinic
about: One paragraph saying what this project is. It is shown when the project opens.
library: gulliver.yaml     # Gulliver's library file: what common is
variants: variants         # shared variants, one folder each
changes: changes           # each person's own changes, in a folder under their name
tests: tests               # common's regression tests
legend: legend.yaml        # optional: the bands of the map, which also order the text story (§6.1)
```

```
corner-clinic/
  bench.yaml               the project file
  gulliver.yaml            the library: common
  legend.yaml              the bands of the map and of the story
  schemas/  models/        common's files; one file for each package, where that can be done
  texts/                   common's Markdown texts
  views/                   common's saved views (docs/QUERY-VIEWS.md)
  tests/                   common's regression tests
  variants/
    evening-opening/       a shared variant
      variant.yaml         its title, what it is for, who shared it and when
      delivery.model.yaml  its changes, compacted: one file for each id and package
      the-case.md          a text that belongs to it
  changes/
    ann/                   one person's own
      draft/               their default variant
        variant.yaml
        0001-add-evening-clinic.model.yaml
        0002-set-opening-hours.model.yaml
      evening-opening/     their changes to a shared variant, not yet shared
        0001-add-a-risk.model.yaml
  guide/                   the project's own guide topics (optional)
```

The bench writes in two places only: `changes/<person>/`, and `variants/` when a person shares or compacts. Common's own files
are written at one moment only, when a variant is adopted (§4.8). A test holds it to that (§8).

## 4. Variants and changes

### 4.1 What a variant is

Reading variant *V* as person *P* is reading three things in order:

1. common's library;
2. `variants/V/`, if *V* is shared;
3. `changes/P/V/`, if *P* has changes to it.

That is Gulliver's own rule: a scenario is a different library path. So a variant is checked, queried, drawn and compared by
Gulliver exactly as common is. Nothing is worked out "as if".

### 4.2 Every change is in a variant

Turning **Edit** on while looking at common puts the first change into the person's default variant, `draft`, moves them to it and
says so. From then on they are in a variant like any other. Nobody else sees it until it is shared.

### 4.3 A change is a file

Each edit is one **operation** from a small closed list. The bench writes it as the next numbered file in `changes/P/V/`, as a
later part of the id it changes. The file's name says what it did; its first comment says who and when.

| on a model | on a schema | on a text |
|---|---|---|
| add an element | add a class | make a text from a view |
| set a property · take a value away | add a property to a class | save an edit |
| link two elements · take a link away | add a link type · add a value to a list of allowed values | |
| remove an element · put one back | describe · set what a property allows | |

- **Undo** removes the last file. The list of changes in a variant is the list of its files, newest first.
- **By hand.** The files are ordinary Gulliver YAML. A person may write or mend them in any editor; the bench follows the files
  on disk and redraws.
- **Checked every time.** The variant is checked after each change. A failure is shown beside the change that caused it. It does
  not stop the work.
- **The bench can do only what Gulliver can say.** Taking a class or a property away from a schema waits on Gulliver's schema
  verbs; until they exist it is not offered.

### 4.4 Making and choosing a variant

**New variant** asks for a name and a line saying what it is for, and makes `changes/P/<name>/`. A selector at the top chooses
which variant is on screen: common, each shared variant, each of the person's own.

### 4.5 Sharing

**Share** moves the files of `changes/P/V/` into `variants/V/`, numbered after any already there, and writes `variant.yaml`. The
default variant is given a proper name when it is shared.

Once shared, anyone may change it. Their changes land in their own `changes/<them>/V/`, visible only to them, and **Share** folds
those in too. It is a merge like any other: if a fold would overrule something another person put there (the same property of
the same element), the bench lists what would be overruled and asks before it writes. The later fold wins, which is Gulliver's
rule for parts.

With no server in this phase, "everyone on the project" means everyone who can read the project folder: a shared drive, or a
repository the team keeps by hand. The bench runs no git commands.

### 4.6 Compacting

A variant that has been worked on for a while is a long run of small files. **Compact** replaces them with the fewest that say
the same thing: one file for each id and package.

- What was added and then removed is gone. Several values set for one property leave the last.
- Texts are left as they are.
- **It is proved before it is written.** The bench resolves the variant from the old files and from the new ones and compares
  the two graphs. If they differ in anything, nothing is replaced and the difference is shown.
- It works on a person's own changes, and on a shared variant.

### 4.7 Comparing

Any two of common and the variants can be compared. A comparison is three things, all from the two resolved graphs:

- **the list**: classes, properties, elements, links and texts added, removed and changed;
- **the picture**: the view on screen drawn for both, with what was added, removed and changed marked on it;
- **the checks**: what checks and tests pass in one and fail in the other.

### 4.8 Adopting

**Adopt** folds a shared variant into common. It is how common moves on, and the only time the bench writes common's files.

- **Common's tests decide.** Common carries its regression tests in `tests/`. The bench runs them on the variant before anything
  is written, and every one must hold. A test is a file, so a variant that means to change an answer carries its own file of
  the same name, in `variants/<V>/tests/`, which is read in place of common's; each test is shown with what the variant did to
  it (added, changed, removed), as part of what is being adopted. A test that does not hold stops the adoption, and the bench
  says which.
- **It is compacted first**, in memory, so what is folded in is one part for each id and package. A model's part is carried
  out on common's own file for that package, or becomes it; a schema's part joins common as a file, or is folded into the file
  common has for exactly that package. No file outside the project folder is written.
- **It is proved**, as compacting is: common after the adoption must resolve to the same graph the variant did before. If it
  does not, nothing is written. It is proved twice: on common's files as they would be, before any is written, and on the
  library as it is afterwards; if the second fails, every file is put back.
- **It looks before it writes.** `adopt` writes only when told to; otherwise it says what adopting would do.
- The variant's folder then leaves `variants/`: what it said is common now. Anyone's unshared changes to it stay in their own
  folder, as a variant of their own on the new common.
- In this phase anyone on the project may adopt. With sign-in it becomes something a role allows.

## 5. Views

### 5.1 The pipeline

Kept from Expert, because a picture that is plain data until the last step can be tested before it is drawn.

```
view definition ──resolve──▶ view data ──┬─ compose ─▶ scene ─ place (ELK) ─▶ placed scene ─ draw ─▶ picture (SVG)
selection, grouping,         boxes, links, │
layout                       containers   └─ write ──▶ text (§6)
```

Only the first step asks Gulliver anything. Layout is ELK, linked in as Rust, so it is the same on every machine and runs in
tests.

### 5.2 The catalogue

Every view Expert has.

| view | of | shows |
|---|---|---|
| Class map | schema | classes as boxes with their properties, links between them, packages as containers |
| Inheritance | schema | which class is a kind of which |
| Around a class | schema | one class, what it refers to and what refers to it |
| Usage | schema | each class shaded by how much the models use it |
| Flow | model | elements along the direction of their links |
| Map | model | elements in bands a room can read; the project's legend says which class sits in which band, and with no legend the bands are the packages (0.15.1) |
| Containment | model | elements nested by a chosen link |
| Neighbourhood | model | one element outwards, a step at a time |
| Trace | model | every path from these elements to those |
| Overview | both | everything as tiles, to find a way into something large |
| Matrix | both | which of these link to which of those, as a grid |
| **Text** | both | a model as a story in the order of the bands; a schema by package (§6) |
| Table | both | a model's elements, a table for each class; a schema's properties, a table for each class (B2a) |
| Changes | both | the text of only what differs from another version (0.5.2) |

Any view can be coloured by **where a thing is said**: common, the shared variant, or my changes.

### 5.3 By package

Every view can group by package: each package a container, its things inside. The library pane lists a schema or a model the
same way. Things whose class has no package sit under "No package".

### 5.4 Selecting

Selecting a thing, in a picture, a text or the library, fills the **properties pane**:

- what it is: its name, class, package and id;
- its properties, each with which file says it (common, the variant, or mine);
- its links out and its links in, each a click away;
- the texts that mention it.

In the picture the thing and its links are lit and the rest is dimmed. **Look around it** opens its neighbourhood.

### 5.5 Editing

With **Edit** on, the properties pane is where changes are made: change a value, add a property (to an element, one its class
allows; to a class, a new one), add a class or an element, link and unlink, remove. Each is one operation and one file (§4.3).
The picture is laid out again with the old order as a hint, so a change looks like a change and not a reshuffle.

### 5.6 A budget on what is drawn

A picture is drawn for a person to read, and one with a thousand links is not read. So each view counts what it is about to
place, and over a budget it folds:

- **Folded packages first.** Every container is drawn shut, as one box that says how many it holds, with one link between two
  packages standing for all the links between what they hold. It is the view choosing where `shut` starts; the person opens a
  package, or asks for everything, and is given it.
- **Text when folding is not enough**, or there is nothing to fold: the things by package or class, each with how many links
  go in and out, so a person picks one and looks around it. It is a third kind of answer, beside the picture and the grid.
- **The answer says so**, in a line the page shows. The limits are the bench's, in one place, and `views` reports them; the
  page holds no rule.

The budget is on links before boxes. Measured on a model of 397 elements and 1,023 links (2026-12-09): with no links it is
placed in a tenth of a second; with them, layered, in one to five seconds, as a picture 59,000 points wide. It was built in B8,
when Northvale, the first large test project, was brought across: "What B8 built" (§12) says the limits and how it is
answered. The views to read a large model by are still the text, the overview, the neighbourhood and the trace.

## 6. Text

### 6.1 The text story

A model can be read as text. The text is **deterministic**: it is written by rule from the model, the same model always gives
the same words, and no model provider is involved.

It is a **story in the order of the map's bands**. The project's legend says which classes sit in which band (in Northvale:
people, what they need, services, who does the work, systems). The story has a section for each band, first to last, and under
it each thing in the band: its name, what kind of thing it is, its description, its properties, and its links to the bands
either side as plain sentences ("is met by Home First"; "rests on the shared record"). So the text reads the way the map does,
from the people to what serves them. Every name is a link that selects the thing.

A model with no legend, and any schema, is told by package instead: a section for each package.

It is **streamed**: the text arrives in reading order as it is written, so a large model starts to read at once.

### 6.2 Editing it makes a document

Editing the story makes a Markdown file in the variant, starting from what was on screen. From there an author, a person or
an agent, refines it.

```markdown
---
title: Why evening opening
view: flow of @corner-clinic      # what it was made from
---
The [evening clinic](@corner-clinic#evening-clinic) meets the need for
[appointments outside working hours](@corner-clinic#need-out-of-hours).

![Who is affected](view:who-is-affected)
```

- A link to a thing is the thing's id after `@`. It can be made by selecting the thing and choosing **Link to this**.
- A picture in a text is a view, drawn from the model each time the text is read.
- The file is the person's from then on. The bench does not write over it.

### 6.3 Texts are part of the variant

- **Links are checked.** A link to something that is no longer in the variant is reported with the file and the line, beside the
  model's own checks.
- A thing's properties pane lists the texts that mention it.
- A text is shared and compared with its variant, like any other file in it.

This is the whole of what the Explorer called a paper, for this phase: Markdown that points at the model. §14 lists what of the
Explorer's papers is left out.

## 7. The agent

Claude, or any other agent, reaches the bench over MCP: `gulliver-bench mcp bench.yaml --as <person>`. It acts for one person.

| it can | with | limit |
|---|---|---|
| **read anything in the project** | `library` · `read-file` · `digest` · `query` · `check` · `view` (as text or SVG) · `compare` · `guide` | common, every shared variant, that person's changes; Markdown too |
| **change that person's changes** | `write-file` · `change` (the operations of §4.3) | the path must be inside `changes/<person>/`; anything else is refused |
| **act for the person** | `new-variant` · `compact` · `share` · `adopt` | the same functions the window's buttons call |

- The limit on writing is in the bench, by path. It is not an instruction the agent is trusted to follow.
- Every write is answered with the variant's check, so the agent sees what it broke.
- It has no shell, no git and no way to write common but by `adopt`, which common's tests guard. Everything it does is a file the person can read and remove.
- It is told the schema: a digest of every class and property, made by the bench from the resolved schema, and the skills
  written for Expert (querying, reading a check, proposing, the schema loop).

A conversation pane inside the window comes later (§14). The MCP face is first because it serves every agent at once.

## 8. The application

```
┌──────────────────────── gulliver-bench (one program) ────────────────────────┐
│  window: a React page in Tauri's web view. Draws what it is given. No rules. │
├──────────────────────────── one table of commands ───────────────────────────┤
│  bench-core   project, people, variants, changes, share, compact, adopt,     │
│               compare, text, checks, the guide, the agent's face.            │
│               `kernel.rs` is the only module that touches Gulliver.          │
│  bench-view   view data → ELK graph → placed scene → SVG. Knows no Gulliver, │
│               no RDF and no file.                                            │
│  gulliver     linked in, unchanged (fetched by cargo at a released tag)      │
└──────────────────────────────────────────────────────────────────────────────┘
```

It runs on macOS, Windows and Linux through Tauri, as Expert does now.

```
gulliver-bench                         the window; opens the last project, or asks for one
gulliver-bench path/to/bench.yaml      the window on that project
gulliver-bench call <command> <json>   any row of the command table, answered as JSON
gulliver-bench render <target> <view>  a view as SVG, or as Markdown when it is words, on standard output or into the file --out names
gulliver-bench mcp bench.yaml --as p   the agent's face
gulliver-bench serve bench.yaml        the window's page on this machine's loopback address, for development
```

Rules of construction, each held by a test.

1. **One table of commands.** The window, `call`, `serve` and `mcp` all read it. Nothing can be done one way and not
   another, but that `mcp` leaves out the four commands that reach beyond the open project (B7).
2. **The person is an argument of every command.** No command works out who is asking from the machine. That is what lets a
   server carry many people later without rewriting anything.
3. **The page holds no rules.** Every fact it shows came from a command; every picture arrives laid out.
4. **Two places to write, and common only on Adopt** (§3). The test runs every command on a copy of the demo project and
   compares the folders.
5. **Follows the files.** A change on disk made by an editor or an agent is seen and drawn.
6. **No git.** The bench runs no version control in this phase.
7. **A feature is a command, a test and a guide topic.** A test fails for a command the guide does not mention.

**Later: serving and sign-in.** The same command table answered over HTTP behind a proxy, the person taken from the sign-in, and
`changes/<person>/` kept on the server. Rules 1 to 3 are there so that this is an addition, not a rewrite. It is worked up,
and not built, in [docs/SERVING.md](docs/SERVING.md). The hosts it could run on, for one person and for many, are set side
by side in [docs/HOSTING.md](docs/HOSTING.md).

## 9. The guide

Documentation is in the program. A guide of short topics, one for each feature, opens from **?** beside the pane it explains,
and from the first page of a project. Topics are Markdown files compiled in; a project may add its own in `guide/`.

Topics, as built (nineteen): what this is · installing · opening a project · the library and packages · views · the map ·
selecting and the properties pane · finding your way · variants · editing · sharing · compacting · adopting · comparing ·
the text, and documents · working with an agent · reading a check · where files go · the command line.

## 10. Test projects

- **Corner Clinic** (new, invented, small): a small model in the whole of PHASe's core, which is small itself (28 classes).
  About twenty things across the core's packages, a legend, and in time one shared variant and one text. It is what the tests
  run on and what a new person opens first. It lives in `examples/`; PHASe is read from its own repository at a stated version, through
  Gulliver's sources (`gulliver fetch`), and never written.
- **Northvale** (from the Explorer, large): brought across at B8, to try the bench at size and with PHASe's profiles. It
  lives in `examples/northvale/`, and its README says what changed on the way.

## 11. What is carried over

Nothing is copied until the step that needs it. "As it is" means the file is taken and renamed; "reworked" means its ideas and
tests are kept and the code is written again to this design.

| from | what | lines | how |
|---|---|---|---|
| expert-core | `kernel.rs`: Gulliver linked in | 140 | reworked at B0: one standing workspace for each library, opened in the project's folder and never the program's working directory |
| expert-core | `views.rs`: resolving the catalogue's views | 707 | as it is, plus grouping by package (B1); it asks Gulliver through the standing workspace, not the working directory |
| explorer-view | `graph/`: view data to ELK to SVG | 755 | as it is, as `bench-view` (B1). It needed none of the Explorer's `measure`, `theme` or `scene` |
| expert-core | `compare.rs`: the difference of two variants, the matrix | 223 | as it is |
| expert-core | `bench.rs`: layers, variants, drafts, operations | 1,026 | reworked: variants as folders, a file for each change |
| expert-core | `commands.rs`, `tools.rs`: the command table and the helper's tools | 876 | reworked into one table with the person as an argument |
| expert-core | `people.rs`: a person and where they were | 380 | reworked, smaller: a name and a last place |
| expert-core | `guide.rs`, `export.rs`, `digest.rs`, `legend.rs` | 867 | as they are. `legend.rs` came at B1, less its colourings and states (§14); `export.rs` is not carried so far: `render` writes SVG |
| expert | the guide's topics, the skills | 14 + 8 files | rewritten to this design's words |
| expert/web | canvas, inspector, library, toolbar | 2,000 | reworked: one page, fewer panes |
| gulliver-expert | `main.rs`: `call`, `render`, `mcp` | 227 | as it is, in the one program |
| explorer | the paper's idea: prose that cites the model | | kept as Markdown with links (§6); the code is not carried |

New here, with nothing to carry: the project file, sharing as a fold, compacting with its proof, adopting under common's tests,
the text story, checked links in Markdown, the agent's limit by path.

## 12. Order of building

Each step ends with something a person can use, and is not begun until the owner says. Each adds its guide topics.

| step | builds | ends with | checked by |
|---|---|---|---|
| **B0 Frame** | the workspace (`bench-core`, the program), the project file, Corner Clinic, the check script | the window opens Corner Clinic and lists its library by package | the two-places test; one command reached from window, `call` and `mcp` |
| **B1 Look** | `bench-view` brought across; the catalogue's views, grouping by package, selecting, the properties pane with links | any schema or model looked at and walked through | a picture test for each view; the page holds no rules |
| **B2 Change** | my changes, the default variant, new variant, the variant selector, Edit, the operations, undo, checks | a model and a schema changed without touching common | each operation gives the same file every time; common unchanged |
| **B2a Use** | text and table views; a new project of a folder; find; back and forward; what a variant changed, marked; a check that goes to its thing; what the page remembers | the bench easy to find one's way in | a project made of a folder; a view kept from one target to the next |
| **B3 Share and compare** | sharing as a fold, changing a shared variant, the comparison in its three forms | two people (two names on one machine) working on one variant | a fold that would overrule is caught; the difference on the picture |
| **B4 Compact** | compacting to one file for each id and package, with the proof | a long variant made short | the two graphs are equal; a broken compaction writes nothing |
| **B5 Adopt** | adopting a shared variant into common, under common's tests and the proof | common moved on by a variant | an unmet test stops it; a changed test is shown; the graphs are equal |
| **B6 Text** | the text story by bands, streamed; editing into Markdown; links checked; "mentioned in" | a variant explained in a document that follows the model | the same model gives the same words; a link to something removed is reported |
| **B7 Agent** | the MCP face: read all, write mine, the four functions; the digest and skills | Claude Code working on a variant beside the person | a write outside my changes is refused |
| **B8 Out** | packaging for macOS, Windows and Linux; the guide read through whole; Northvale brought across; the budget on what is drawn (§5.6) | something to hand to a colleague | the guide test; the three builds; a large model opens folded |

### What B0 built (2026-12-06)

The frame: `bench-core`, the one program `gulliver-bench`, the page in `web/`, Corner Clinic, and `tools/check.sh`.

- **The project file** is read and checked; a wrong one says which line and what a project file may say. The library file
  must be called `gulliver.yaml`, since that is how Gulliver finds one.
- **Six commands** in the one table: `project`, `library`, `contents`, `stamp`, `guide`, `commands`. `contents` gives a
  schema's classes or a model's elements by package.
- **Four ways in**, all through `Bench::call` with the person as an argument: the window, `call`, `mcp`, and `serve` (the page
  in a browser on this machine, for development). One thread owns the project and what Gulliver has loaded.
- **The window** opens the project it is given, else the one the folder is in, else the last one; *Open…* asks for a file. The
  last project is the one thing it keeps outside a project, in the program's settings folder.
- **The page** shows the library by package in a list and laid out beside it, the project's first page, and the guide.
- **Corner Clinic**: 25 things in five of PHASe core's packages, with three regression tests that pass.
- **The guide** has five topics; a test fails for a command it does not mention.
- **Checked** by 15 tests and `tools/check.sh`: the two-places test (nothing writes yet, so it proves the harness), the same
  command giving the same answer from `call`, `mcp` and the page's bridge, a broken file left out and reported, the library
  following the files. The page was looked at in a browser. The real window was started on Corner Clinic and its page was seen
  to ask for and be given every command; it was not looked at by eye, and *Open…* was not tried.

Left for later steps: nothing here draws a picture or selects a thing (B1); `mcp` offers every command because none writes yet,
and the limit by path comes with the commands that write (B2, B7); packaging and an application icon of its own (B8).

### What B1 built (2026-12-06)

Looking: every view in the catalogue but the text, grouping by package, selecting, and the properties pane.

- **`bench-view`** is Expert's view engine brought across as it was: four files, 755 lines, with its three tests. It needed
  none of the Explorer's `measure`, `theme` or `scene`; it measures text by a rule of thumb. ELK is linked in as the crate
  `elk-layout` (EPL-2.0 or GPL-3.0-or-later: §13's open question). None of it is in this repository.
- **Gulliver is asked through the standing workspace** (`view_schema_id`, `view_model_id`), not through its command line's
  entry, so a view does not depend on where the program was started. `kernel.rs` is still the only module that touches it.
- **Three commands**: `views` (the catalogue for one target: each view, what can be set about it, the choices and where each
  starts), `view` (a picture as SVG, laid out, with what its colours mean; or the matrix as a grid) and `thing` (what the
  properties pane shows). `gulliver-bench render` writes a view's SVG to standard output or a file.
- **Eleven views** (§5.2 less the text): class map, inheritance, around a class, usage, overview and matrix of a schema; flow,
  map, containment, neighbourhood, trace, overview and matrix of a model.
- **By package**: any picture grouped by package, by class or not at all; a container shut into one box and opened again. A
  thing keeps its colour from one view to the next.
- **Colour by the file that says it**: the form "where a thing is said" takes while there is only common. Common, the variant
  and mine come with B2.
- **Every model together** (0.15.1, `kernel.rs` `ALL_MODELS`): `model:@all-models` is a model that imports each of the
  others, written by the bench in the machine's folder for passing files, never in the project, and given to Gulliver
  as one more entry when it is first asked for. `library` answers it as `together` where there are two models or more;
  it is not listed among the ids, not checked as a model of the project's, and `change` refuses it. The budget (§5.6)
  is what keeps a large one from being drawn whole.
- **The map and its legend**: `legend.yaml` says the bands, the property that is a name, how many abreast, and optionally the
  links and their words. Corner Clinic has one, with six bands. Colourings and states are left out (§14).
- **Selecting**: the properties pane says what a thing is, its properties each with the file that says it and whose that file
  is, and its links out and in, each a click away. An element's class opens in its schema. A class shows the properties it
  inherits with the class each comes from. In the picture the thing and its links are lit and the rest dimmed; **Look around
  it** opens its neighbourhood.
- **The page** has a toolbar, the picture and the properties pane. Its selectors are drawn from `views`; a test fails if the
  page's source names a view or a layout.
- **The guide** has three more topics, eight in all: *Views*, *The map*, *Selecting and the properties pane*.
- **Checked** by 44 tests (15 before) and `tools/check.sh`. Every view of Corner Clinic and of PHASe's core is drawn and
  tested as a picture: nothing drawn on top of anything else, every thing inside its package, the bands top to bottom, nesting,
  a shut container, colour by file, and the same ask giving the same picture. An element's and a class's properties and links
  are tested with their files. The page was looked at in a browser at 1400 by 900: every view, selecting from the picture and
  from the list, walking by links, an element's class in its schema, *Look around it*, shutting a container, the guide. The
  real window was not opened at this step.

Known, and for B2 to settle: **the file that says a thing** comes from Gulliver, which keeps each file of a model apart. A model
that takes something back is held as one whole, and then the pane says *file not known*. A person's changes take things back,
so B2 has to say where a thing is said from the variant's own files.

Left for later: the texts that mention a thing (B6); laying a picture out again with the old order as a hint (B2, §5.5);
Gulliver's viewpoints, which this design does not ask for and the bench does not offer; PDF. A view or a selection asks Gulliver
afresh each time: tens of milliseconds on Corner Clinic, not yet measured on anything large.

### What B2 built (2026-12-10)

Changing: a model and a schema changed without touching common.

- **A variant is a reading of Gulliver's library**: common's library, then `variants/<variant>/` if it is shared, then
  `changes/<person>/<variant>/`. Gulliver reads a variant exactly as it reads common; the bench holds no merged copy.
  `library`, `contents`, `view`, `thing`, `offers` and `stamp` each take `variant`.
- **Six commands**: `variants`, `new-variant`, `change`, `changes`, `undo` and `offers`. Commands are now named in kebab-case.
- **A change is one small file**, `changes/<person>/<variant>/NNNN-<operation>-<thing>.model.yaml` or `.schema.yaml`: Gulliver's
  own YAML, a part of the model or schema it changes. Its first line is a comment saying who, when and what. A file written
  or mended by hand is followed like any other.
- **Thirteen operations.** On a model: `add-element`, `set-property`, `take-value`, `link`, `unlink`, `remove-element`,
  `put-back`. On a schema: `add-class`, `add-property`, `allow`, `add-link-type`, `add-allowed-value`, `describe`. The same
  operation on the same library writes the same file but for the minute in its comment.
- **The default variant**: a change made while looking at common goes into the person's `draft`, made on the spot, and the
  answer says so; the page moves there.
- **Undo** removes the person's last change file. **Changes** lists a variant's files, newest first.
- **Checked every time**: after a change Gulliver checks what it touches, the target and, for a schema, the models written
  with it. A failure does not stop the work. What a change broke is written into its file as `# broke:` comment lines, so
  the list can show a failure beside the change it came with for as long as it still fails. A change Gulliver cannot read at
  all is not kept: the file is removed and the refusal says what Gulliver said.
- **Where a thing is said** is now common, a shared variant, or mine, by the folder the file is in. `thing` reads what is said
  from the resolved whole, so what a later file took away is gone.
- **The page** has the variant selector and *New variant* in the bar, an *Edit* tick, and *Changes*. With Edit on the
  properties pane takes changes: a value typed over, a × beside a value or a link, forms to set a property, link, remove, put
  back, add an element or class or link type, describe. What the forms offer is the answer to `offers`; the page holds no rule
  about what a schema allows.
- **The guide** has three more topics, eleven in all: *Variants and your changes*, *Editing*, *Reading a check*.
- **Corner Clinic** was brought up to PHASe 0.9: `con-lease` is a Condition, since Constraint is gone.

Limits, known and left:

- Gulliver unions a class's descriptions across parts and cannot replace one. `describe` adds one, and the bench shows the
  one said last. A real replace needs Gulliver.
- `put-back` brings back an element and the links between it and the model's own elements as they stood before it was
  removed. Links from other models' elements are refused.
- Nothing takes a class, a property or a link type away from a schema yet.
- **What an element is can be changed (0.13.1).** `change-class` takes the element away and declares it again of
  the new class, which is how Gulliver replaces one; `rename` does the same under a new id and moves the links to
  it. A rename writes `# was: <new> <old>` into its file, as `# broke:` is written, and compacting keeps the line:
  a comparison reads it and shows one element whose id changed. `suggest-id` proposes an id as the model writes
  its own, free in every variant the person can read; `change` answers `elsewhere`, the variants that have given
  the same id. Left: a link from another model's element stops both operations, an id an element had is not given
  again, even back to that element.
- **Ids that clash stop an adoption (0.13.2).** An id the variant gives a new element, which another variant the
  adopter can read gives one too, is listed, and nothing is written unless the call says `clash: adopt`
  (`adopt/clash.rs`). A variant someone has not shared is not read. A variant that came to clash with common
  because the other was adopted first is not found afterwards: its element is common's.
- **A class's package cannot be moved by a change file** (tried 0.13.1): a second file that gives the class
  another package, on the class or as the file's, adds a second `gul:package` and leaves the first, which the
  bench goes on showing. Moving one needs the declaring file changed, or Gulliver.
- `render` draws common only; the other four ways in take a variant. (No longer so: `render` takes what `view`
  takes, `variant` and `against` among it.)
- `mcp` offers every command, `change` included: an agent's changes go into the folder of the person it runs as.
- Sharing, comparing, compacting and adopting are B3 to B5. Common's tests in `tests/` are not run until B5.

Checked by 107 tests (44 at B1) and `tools/check.sh`: each operation gives the same file every time; common's files are
compared byte for byte before and after; each operation does what it says; undo; a failure shown beside its change; an
unreadable change not kept; refusals; a new variant; a file written by hand. The page was driven by script in a
browser under `serve` and in the real window (WebKit), each on a copy of Corner Clinic: a change from common into draft, set,
link, type over, unlink, remove, put back, the list, undo, a class, a property, a description, a refusal, a new variant. The
new commands were called over MCP and from the command line. Nobody has yet looked at it by eye in the window.

### What B2a built (2026-12-10)

The owner used B2 and asked for what makes the bench easier to use before it goes on to sharing: five things of their
own, and seven proposed with them, all agreed. Version 0.4.0.

- **Text and table** are two more views, of a schema and of a model, and a target opens as text. *Text*: every thing,
  package by package, with what it says and what it links to. *Table*: a model's elements, a table for each class, a
  column for each property and each link; a schema's properties, a table for each class. Both are made in Rust
  (`views/text.rs`, `views/table.rs`) and both select. `views` says the **form** each view's answer takes (`picture`,
  `grid`, `words`, `tables`), which is what the page acts on. This text is not yet §6.1's story by bands, which is B6.
- **A new project** (§3): `survey` looks at a folder and answers the library entries that would select what it holds,
  the ids they give, and the schemas its models want that are not there; `new-project` writes `bench.yaml`, and
  `gulliver.yaml` where there is none, and opens the project; `open` opens another. The bench can run with **no project
  open**: those three and `commands` answer, and every other command says that none is. If the new project cannot be
  opened, what was written is taken away again.
- **Find**: `find` answers every class and element whose name or id holds a text, across the library.
- **What a variant changed is marked**: `contents` gives each thing a `change`, `added` or `changed`, found by
  comparing the variant with common (as of 0.6.0, by the one comparison below; it was `mark`, from a reading of its
  own). The list, the picture, the text and the table show it.
- **A check that takes you there**: a failure lists the things its words name. Gulliver's check gives words and no
  place, so the bench finds them by id in the words.
- **The page remembers**, in the window's own storage, for a project and a person: what is folded, the widths of the
  panes, the variant, the target, and the view. The view a person chose last is where the next target opens, where it
  has that view; else the one they chose last for a target of its kind; else the text.
- **Back and forward** along where the person has been; **models before schemas** in the list, every group folding;
  **Save picture**; **Show file** (`reveal`).
- **The guide** has one more topic, twelve in all: *Finding your way*.

What was asked and is not as asked:

- **Describe replaces** was already so, as far as the bench can make it: the bench shows the description said last.
  Gulliver still holds both. A real replace is in the backlog for Gulliver (§15).
- **Files changed outside** were already seen, by the stamp the page asks for every few seconds. It was tested here
  with a file added and corrected by hand, and written into the guide. A variant made outside the page (by an agent)
  is not listed in the selector until the page next reads the library.

Limits, known and left:

- A mark says a thing is not as common has it, not what differs, and what a variant removed is not marked. Both wait
  for the comparison (B3).
- A new project of an empty folder has nothing in it, and the bench has no operation yet that begins a model or a
  schema: a first file is written by hand or by an agent.
- `survey` reads YAML and JSON, six folders deep, and passes over hidden folders, `target`, `node_modules`, and a
  project's own `changes/` and `variants/`.
- `survey`, `open` and `reveal` reach anywhere on the machine the bench runs on. That is right for a person at their
  own computer, and is to be narrowed for the agent in B7.
- The native dialogs (choosing a file or folder, where to save a picture) and `reveal` were not exercised by a test:
  each opens a window of the computer's own.

### What B3 built (2026-12-11)

Sharing and comparing, with two people (two names on one machine) working on one variant. Version 0.5.0.

- **Share** (§4.5, `share.rs`): `share` moves the person's change files of a variant from `changes/P/V/` into
  `variants/V/`, numbered after what is there, and writes `variant.yaml` where the shared folder has none. A variant
  not yet shared may be given a name and a line as it is shared; `draft` must be given a name. The person's folder
  for it is taken away when nothing is left in it. It is the first time the bench writes in `variants/`.
- **Changing a shared variant** needed nothing new: a change to one lands in the changer's own folder for it, as B2
  built it, and `share` folds it in.
- **A fold that would overrule is caught.** Before it writes, `share` reads three versions with Gulliver: common, the
  shared variant as it stands, and the shared variant with the person's changes. What the first two differ in is
  what the variant put there; what the last two differ in is what the fold does. Where the two meet (the same
  property, link, name or class of the same thing; a thing added there and taken away here; a thing taken away there
  and put back here) and a shared file that names the thing was written by **someone else**, it is an overrule. Then
  nothing is written and the answer lists each one, with what the variant says, what it would say, and who put it
  there. `overrule: write` shares all the same, and the later fold wins. What a person shared themself they may
  change again unasked.
- **Compare** (§4.7, `compare/`), in its three forms, all from the two versions as Gulliver reads them:
  - *the list*: `compare`, `from` one version `to` another, answers every class and element added, removed and
    changed, by schema and model. One that changed says what changed: a property, a link, its name, an element's
    class, a class's description, each with what it was and what it is.
  - *the picture*: `view` takes `against`. The view is resolved in both versions; things and links only the version
    on screen has are marked added, things that say otherwise changed, and things and links only the other has are
    drawn in, marked removed, inside the container that held them. The key says what the three colours mean.
  - *the checks*: `compare` answers what Gulliver's check finds wrong only in one, only in the other, and how many
    in both.
- **The page**: the Changes sheet has Share, with the name and the line for a variant not yet shared, the list of
  what would be overruled and *Share all the same*. The bar has *Compare with…*, which marks every picture, and
  *Differences*, the list and the checks; a thing in the list is a click away, one that was removed in the version
  that still has it.
- **The guide** has two more topics, fourteen in all: *Sharing a variant* and *Comparing*.
- Twenty-two commands. Seven tests in `tests/sharing.rs`: the two people, the fold caught and then written, one's
  own overruling nobody, the list, the checks, the picture.

Limits, known and left:

- **Who put it there** is read from the first comment of the shared files that name the thing. A file written by hand
  that does not say who wrote it counts as somebody else's, without a name.
- **What follows from a change is listed with it.** Putting back an element someone removed puts its links back
  too, and each element those links leave is listed as overruled, which is true and is more lines than a person
  expects.
- **Sharing does not stop for the check.** A variant that fails Gulliver's check can be shared; `changes` and
  `compare` say what is wrong.
- **Texts are not compared**, there being none until B4; nor are common's tests, which are not run until B5 (§4.8).
- The matrix was not marked by `against` until 0.7.0, nor did `thing` say what became of the thing it describes;
  both do now (below). (The text and the table were not marked either, at first; 0.5.2 marks them, and adds the
  view *Changes*, the text of only what differs.)
- **A removed thing on a compared picture cannot be selected** there: the version on screen has no such thing, and
  the properties pane says so. The Differences list goes to it in the version that has it.
- The comparison reads every schema and model on the library in both versions each time it is asked for. On a large
  library it will want keeping (§5.6's budget is on what is drawn, not on this).
- Two people sharing in the same second, on a shared drive, are not kept apart: there is no lock. It waits for the
  server (§10).
- **After B3, from use** (0.5.1, 0.5.2): a change that changes nothing is refused (a link already there, a value
  already said); `tests/seeing.rs` makes every edit Corner Clinic's elements are offered and checks every view shows
  it; `view` with `against` marks the text and the table as well as pictures, listing in what was removed and, for a
  changed thing, the lines and cells as they were; the view `changes` is the text of only what differs, against
  common unless told otherwise; and the start page lists the projects open lately, kept by the window, not the
  project. And `offers` lists, for each link of a
  selected element, the elements it can be made to (0.5.3), so the page's *Link it* form offers only those.
- **One comparison, stated in every answer** (0.6.0). Before it, what became of a thing was worked out three
  times (for the list's signs, for `compare`, for the marked views), named three ways, and for a plain look at a
  variant the page painted the picture's signs itself, so `render` and an agent did not see them. Now:
  - one word, `Change`: `added`, `changed`, `removed`, in every answer that says what became of a thing;
  - one value, `Comparison`: every thing that differs between two versions of a target, and what differs in each,
    made once and read by `compare`, by `contents` and by every view;
  - every `view` answer has `versions`: the `variant` it shows, and `against`, which names the other version, says
    how much of the difference the view shows (`full`: what was removed is drawn or listed in, and a changed thing
    says what it was; `signs`: only that a thing was added or changed) and
    gives the `changes`, the same list `compare` answers for the target. A variant looked at with nothing asked is
    set against common by signs; with `against` given, or in the view *Changes*, in full; common alone is set
    against nothing;
  - the bench draws the signs: a signed box keeps its colours and takes a heavier edge in the colour of its change,
    in the SVG, so the window, `render`, `serve` and an agent get the same picture;
  - the page works out none of it. A refusal says its kind (`no-project` among them) beside its sentence;
    `variants` says of each version whether it has changes to list and what it can be compared with; `change` says
    what it removed.
- **The last three places that did not say** (0.7.0):
  - a cell of the matrix says what became of it, in `change`, and in full what it said before, in `was`. A cell
    counts links and stands for no one thing, so it is not marked from the list of things that differ: the grid
    is set beside the same grid of the other version, cell by cell. In full, the rows and columns only the other
    version has are listed in, their cells empty and removed. A cell is now `{says, change, was}`, where it was a
    bare text;
  - `thing` takes `against` as `view` does, and says in `versions` which version it read, which it is set beside,
    and what became of the thing, with each way it differs: what `compare` says of it. The properties pane shows
    it under the name;
  - a refusal's kind reaches every way in: `call` writes the refusal on standard error as the JSON `serve` sends,
    and `mcp` gives it as the tool result's structured content, with the sentence as its text.
  What this costs: `thing` in a variant now reads what the target says in both versions, on every selection.
- `place.rs`'s long functions, which were to be tidied at the start of this step, were left as they are.

### What B4 built (2026-12-11)

Compacting, with the proof: a long variant made short. Version 0.8.0.

- **Compact** (§4.6, `compact/`): `compact` takes a `variant` and which of its files, `of`: `mine` (the person's own
  changes to it, the default) or `shared` (the variant as everyone reads it). It replaces the folder's change files
  with one for each schema or model and package, named `NNNN-compact-<id>-<package>.<kind>.yaml` and numbered from
  one, so the next change is the next file as ever. `variant.yaml` and any other file in the folder are left.
- **A model is compacted by its difference** (`compact/model.rs`), not by replaying its files. Gulliver reads the
  model without the folder's files and with them; what each of the model's own elements says in the two readings is
  set side by side, and only the difference is written: an element declared, `retract`, `unset`, `unlink`, `links`.
  So what was added and removed leaves nothing, a property set several times leaves its last value, and a thing
  removed and put back is not mentioned. Names are written as the model's own files write them.
- **A schema is compacted by folding its files** (`compact/schema.rs`), as Gulliver merges the parts of one: every
  declaration of a class becomes one, and the last declaration of a property is kept. Where the files say twice
  what a part can say once (a description, or what a part takes away), the fold begins a later file; that is the
  only time a package has more than one.
- **The proof** (`proof.rs`, which B5 uses too). The new files are written into a folder beside the variant's whose
  name begins with a dot, so nothing reads it. Gulliver then reads the library with the old files and with the new,
  and every statement (triple) of every schema and model is compared, read with one plain query and nothing left
  out. A thing with no id is written as what it says, since its label differs from one reading to the next; a
  statement made twice is one. Where the person has changes of their own above a shared variant, the proof is made
  with them too. If the readings are the same, the old files are removed and the new moved in. If they differ, or
  Gulliver cannot read the new files, **nothing is replaced**, and `differs` lists each statement only one reading
  makes.
- **A compacted file says who** made the changes in it (`# ann and ben, <when>: the changes to ..., compacted`), and
  `share` reads each of them when it says whose work a fold would overrule. What the changes broke when they were
  made is kept with the first file.
- **`changes` says what can be done**: `undo` is the file `undo` would take back (nothing, when the last is a
  compacted file, which `undo` refuses), and `compact` lists which of `mine` and `shared` has something to gain. The
  page's Changes sheet shows a button for each and holds no rule of its own.
- **The same model reads and draws the same, however its files are split.** Gulliver gives things and links in the
  order its files say them, so a compacted variant came out laid out differently. The kernel now gives things by
  id and links by their ends and name (`Seen::in_order`), for every view. Pictures made by 0.7.0 may be laid out
  differently by 0.8.0; from here they do not move.
- Checked by `tests/compacting.rs`: a variant of 22 changes becomes 6 files and says the same (`compare`, the text,
  the tables, the map, the flow, the inheritance picture, the check); it is worked on afterwards as before; a
  shared variant is compacted for everyone with a second person's changes above it; a file written by hand that
  says what the bench does not write is caught by the proof, and nothing is written.
- Guide: `compacting`.

What it does not do, and what it costs:

- It compacts what the bench itself writes. A model file written by hand with a link that has an id of its own
  (`relationships:`), a `restore`, or a link to another model's element under a label none of the files uses is not
  written again; the proof finds what is missing and nothing is replaced. The variant goes on as a long one.
- The old files are removed and the new moved in one after another, not in one step. If the program is stopped
  between the two, the new files are still in the staging folder beside the variant's.
- The proof reads every schema and model on the library twice, or four times when the person has changes above a
  shared variant. On Corner Clinic that is a second or two.
- The count of statements is not compared, only which are made: Gulliver writes the shapes it checks by once for
  each file, and they have no ids.

### What B5 built (2026-12-12)

Adopting: common moved on by a variant, under common's tests and the proof. Version 0.9.0.

- **Adopt** (§4.8, `adopt/`): `adopt` takes a shared `variant` and `write`: `no` (the default: say what adopting
  would do, and write nothing) or `yes`. The answer has an `outcome` (`ready`, `adopted`, `tests-unmet`,
  `not-the-same`, `not-read`), each of common's `tests` with what became of it and what the variant did to it,
  common's `files` with how each is written (`merged`, `new`, `replaced`), what `differs` when the proof fails, and
  the new files the library does not read (`unread`).
- **Common's tests, run on the variant** (`tested.rs`; Gulliver's own test runner, through `kernel::test`). The
  tests in force are common's test files with the variant's file of the same name, in `variants/<V>/tests/`, in
  its place. Each file is for the schema or model its `id:` names, or its file's name. Each test is compared by id
  with common's, so the answer says `added`, `changed` or `removed`; a removed test is listed and not run. Any test
  that does not hold stops the adoption: outcome `tests-unmet`, and no file is worked out. `share` now carries a
  person's `changes/<P>/<V>/tests/` into the shared variant.
- **Compacted first, in memory** (`compact::pieces_of_shared`): the variant's files in `variants/` are not touched
  until the adoption is made.
- **A model's part is carried out on common's own files** (`adopt/model.rs`): a `retract` removes the element from
  the file that declares it, `unset` and `unlink` remove the values and links where the element lies, what an
  element is declared to say is merged into it, and a new element goes to the file holding most elements of its
  package, or to a new file `<model>-<package>.model.yaml`. Common's files take nothing away afterwards. Only the
  files touched are written.
- **A schema's part joins common as a file** (`adopt/schema.rs`): `<schema>-<package>.schema.yaml`, beside common's
  files of the schema that lie in the project, or in the project's `schemas/`. It is folded into a file of common's
  only when that file lies in the project and holds exactly that package. A schema read from outside the project
  (PHASe) is never written: it gains a file in the project. Corner Clinic's `gulliver.yaml` has a
  `schemas/*.schema.yaml` entry for that; the bench does not edit `gulliver.yaml`.
- **Proved twice** (`proof.rs`). The files as they would be are written into `variants/.<name>-adopting/`, which
  nothing reads; Gulliver reads the library with each of its files, the copy in place of one written again, and
  the new ones, and every statement is compared with the variant's. If anything differs: `not-the-same`, nothing
  written. Told to write, the files are written with what was there kept, and the library as it now is is proved
  again; if it differs every file is put back (and a folder made for one taken away), and the outcome is `not-read`
  when a new file is not among those the library reads, else `not-the-same`.
- **The variant leaves `variants/`**: its change files, `variant.yaml` and its test files are removed, and the
  folder if nothing else is in it. A test file the variant changed becomes common's. Unshared changes stay in
  `changes/<person>/<V>/`, a variant of the person's own on the new common, and read as they did.
- **`changes` says `adopt`** when the variant is shared, and the Changes sheet shows **Adopt into common**
  (`Adopt.tsx`): look first, then adopt. The page holds no rule of its own.
- Checked by `tests/adopting.rs`: a variant that changes the schema and three packages of the model is adopted, and
  common says what it said (text and tables of both), with the variant gone, only the named files written and no
  `retract` in them; looking writes nothing; **an unmet test stops it**; **a changed test is shown**, passes in its
  changed form and becomes common's; **the graphs are equal** or nothing is adopted (a hand-written link with an id
  of its own); a new file the library does not read is put back; unshared changes stay and read the same; only a
  shared variant is adopted.
- Guide: `adopting`.

What it does not do, and what it costs:

- A file of common's that is written is written afresh from what Gulliver reads of it: the comments at its head are
  kept; comments further in, the order of keys and the layout are not.
- What the bench itself cannot write (as B4) cannot be adopted: the proof finds it and nothing is written.
- Other variants are not looked at. One that takes away, or changes, what the adopted variant also removed is
  refused by Gulliver afterwards until its file is mended. The bench does not yet say which variants those are.
- The files are written one after another, not in one step. If the program is stopped between them, common is part
  written and the files as they should be are in `variants/.<name>-adopting/`. A project in a repository can be
  put back from it.
- A test the variant changed must hold in its changed form. The bench shows that it was changed; whether the change
  is right is for the people adopting to say.
- Tests are run on the variant before the adoption, not on common after it: the proof says common is the same
  graph, so they would answer the same.
- Gulliver is asked to read the library five times to look, and once more to write.
- Anyone may adopt (§4.8). No one is asked twice beyond the look-then-write of the page.

### What B6 built (2026-12-12)

Text: the model told as a story, and documents that point at it. Version 0.10.0.

- **The story** (§6.1, `views/text.rs`): the `text` view of a model whose project has a legend is told by the
  legend's **bands**, first to last, then a section `Not on the map` for what no band places; within a section,
  things in name order. A model with no legend, and any schema, is told by **package**. The answer says which in
  `by` (`bands`, `packages`) and has `sections`, each a `title` and its `things`. Each link out is a sentence: its
  `words` are the legend's for that link (`links:` in the legend file), or else the link's name set out as words
  (`realisedBy` is "is realised by"; `extends` is "is a kind of"). The `changes` view is the same story of only
  what differs. Nothing but the model and the legend is read, so the same model gives the same words however its
  files are split.
- **In parts** (`commands::call_in_parts`, `Part`): any command can be answered in parts. A view that is words
  gives `begin` (the answer with no sections), a `section` for each section in reading order, then `end`; anything
  else gives one part, `whole`. `gulliver-bench call --parts` prints a part a line; `serve` answers
  `POST /parts/<command>` as lines of JSON (`application/x-ndjson`); the window has a channel. The page asks for
  every view this way and draws each section as it comes. A call that is refused is refused as it is whole.
- **As Markdown** (`texts/written.rs`): `render <target> text` writes the story as Markdown, each name a link.
- **Documents** (§6.2, `texts/`): a text is a Markdown file in a `texts` folder: common's in the folder the project
  file names (`texts:`, `texts` unless said), a shared variant's in `variants/<V>/texts/`, a person's in
  `changes/<P>/<V>/texts/`. Of files of one name the nearest stands: mine, then the shared, then common's. A link
  to a thing is `[name](@<id>#<local id>)`; a picture is `![caption](view:<view>)`, of the schema or model the
  text's `view:` line names unless it says its own (`view:<view>@<id>#<focus>`). Read with `pulldown-cmark`.
  `texts` lists a version's texts; `read-text` gives one as Markdown and as HTML with each link found; `new-text`
  starts one from a view that is words (its Markdown) or a picture (the picture), never over a text that is there,
  and into `draft` when asked of common; `write-text` writes the person's whole file.
- **Links are checked** (§6.3, `texts::check`): a link or picture that points at nothing is reported with the
  text, the file and the line, by `read-text`, counted by `texts`, and listed by `changes` in `texts` beside the
  model's own check. `thing` lists the texts that mention the thing (`mentioned`, each with its line) and gives
  the `link` a text writes to reach it.
- **With the variant**: `share` carries a person's texts into the shared variant; `adopt` makes the variant's
  texts common's. `stamp` covers the texts, so a page that asks sees one written.
- **The page**: the library pane lists the texts and has **Make a text of this**; `Document.tsx` shows a text, with
  its pictures drawn and each name selecting its thing, and has **Write**, **Link to this** and **Save**; the
  properties pane has **Mentioned in**; the Changes sheet lists links that point at nothing.

Checked by: the same model gives the same words (asked twice, on two copies, and with a file split in two); a link
to something removed is reported, with its line, by all three commands.

Limits, as built:

- The text is worded whole, then sent in parts: the first section is not sent before the last is worded. It takes
  milliseconds for the models here; a very large one waits for the wording, not for the sending.
- `mcp` answers whole. An agent has no use for a half text.
- No command removes a text, or takes back a person's own in favour of the shared one: the file is deleted by hand.
- `compare` does not list texts. `texts` says of each whether it is `added` to or `changed` from common's.
- HTML written in a text is shown as text, not run. Only `https:`, `http:` and `mailto:` links are followed.
- A text's own words are not marked when a variant is compared; the story is, as the text view was.
- A text is written whole each time. Two people writing one shared text each have their own file; the bench does
  not fold them.
- A picture in a text is drawn at the view's own settings, and is not walked through: no selecting in it.

### What B7 built (2026-12-12)

The agent: Claude Code, or any other agent, working on a variant beside the person. Version 0.11.0.

- **The agent's face, narrowed** (§7, `mcp.rs`, `commands::Reach`): every command says how far it reaches,
  `project` or `machine`. `gulliver-bench mcp` offers the commands that stay within the open project and refuses
  the four that reach beyond it (`open`, `survey`, `new-project`, `reveal`). `commands` says each one's `reach`.
- **Told on connecting** (`mcp::briefing`): whom the agent acts for, the limits, the skills with what each is for,
  what is on the library, and the names of every schema's classes by package (left out past 1,500 characters,
  where `digest` is pointed at instead).
- **Read anything** (`files.rs`, `query.rs`, `digest.rs`, `check.rs`): `read-file` gives any file in the project's
  folder, or of its library, as text, and refuses another person's unshared changes. `query` asks a schema or a
  model a SPARQL SELECT or ASK in any version, and passes on Gulliver's warnings. `digest` says a schema whole in
  Markdown, every class and property with what it is for, made from the schema as Gulliver resolves it. `check`
  says what is wrong in a version: Gulliver's failures in one schema or model or all of them, the links in its
  texts that point at nothing, and the files Gulliver passed over.
- **Write mine** (`files.rs`): `write-file` writes one file whole, inside `changes/<person>/<variant>/` and nowhere
  else. The path is made of plain names (no `..`, not from the top of the disk), must lie in a variant that is
  there (`draft` is begun if it is not), and is followed on disk before any folder is made, so a link that leads
  out gets nothing written where it leads. Anything else is refused with the new kind `not-allowed` (HTTP 403).
  **The limit is the command's own, by path**: it holds from the window, `call` and `serve` as it does from `mcp`.
- **Every write is answered with the variant's check**: `write-file` answers with what `check` says of the
  variant as it now stands; `change` already answered with what it broke, and `write-text` with the text's links.
- **The skills** (`skills.rs`, `crates/bench-core/skills/`): `skill` lists them and gives one. Four, rewritten from
  Expert's to this design's words: `working-in-a-variant`, `querying`, `reading-a-check`, `the-schema-loop`. A
  project adds its own, or replaces one, in a `skills/` folder. A fifth, `making-a-view`, came with Q3 (0.15.0).
- The guide topic `working-with-an-agent`.

Checked by: a write outside my changes is refused (common's files, a shared variant, another person's changes,
the person's folder outside a variant, `..`, a path from the top of the disk, a link out of the folder), and
nothing is written.

Limits, as built:

- **The agent is not shut in by the bench alone.** An agent such as Claude Code has its own file and shell tools;
  the bench limits what is done through the bench. Keeping the agent to the bench's tools is the setting of the
  agent, not of the bench.
- No command deletes a file. `undo` takes back the last change; anything else written is removed by hand.
- A file is written whole, and a file that is there is written over without asking. Change files written by hand
  are not numbered by the bench: the writer names them, and their order is their names'.
- `read-file` reads text of up to a megabyte. Everything in the project's folder is readable, a `.git` folder
  included, except other people's unshared changes.
- `query` answers 200 rows unless told otherwise, with ids in full. It does not ask across versions: the same
  query is asked of each.
- `unreadable` is what a write would say were the variant not readable at all. No file written into a variant has
  been found to cause it: Gulliver passes over a file it cannot make sense of (`skipped`) and reads the rest.
- The digest has no usage: it says what the schema allows, not how the models use it. `query` answers that.
- There is no conversation pane in the window (§14). The window shows what the agent did because it follows the
  files, every three seconds while it is on screen.
- `mcp` speaks on standard input and output only; `serve` is not an MCP server.

### What B8 built (2026-12-12)

Out: something to hand to a colleague. Version 0.12.0. It is the last step of this phase.

- **The budget on what is drawn** (§5.6, `views/budget.rs`): a picture counts the boxes and the links it is about to
  place, and over **150 links or 400 things** it is not drawn as it stands. It is **folded**, every container shut;
  or, where there is nothing to shut or that is still too much, **listed**: answered as tables, a table for each
  package or class, each thing with how many links go in and out. The answer says so in `over` (how much there was,
  what was done, and a line for a person), and a picture says which containers are `shut`. `views` reports the
  limits as `budget`. **`shut` not said lets the view choose; said, it is done whatever the size**, and `[]` draws
  everything. The page shows the line with **Draw all of it**, and starts what it shuts and opens from what the
  picture says is shut: it holds no rule of its own.
- **Northvale** (§10, `examples/northvale/`): the large example, brought across from the Explorer and adapted to PHASe
  0.12. Four models, a profile, thirteen tests, a legend, and the board paper as eight texts whose 169 links all lead
  somewhere. Its largest model (200 things, 335 links in the flow) opens folded.
- **Packaging** (`tauri.conf.json`, `tools/package.sh`, `.github/workflows/package.yml`): an application and a disk
  image on macOS, an installer on Windows, a `.deb` and an `.rpm` on Linux. The workflow builds all three when it is
  run by hand, and keeps what each made with the run for a fortnight.
- **The page is in the program** (`serve.rs`, `Page`): `serve` gives a browser the page compiled into the program, the
  one the window shows, so what is installed needs nothing of a checkout. `GULLIVER_BENCH_WEB` still names a folder
  to serve another from. `serve --port 0` takes any free port and says which.
- **The guide, read through whole**: what it said of the build ("so far", "a later step") is now what the program
  does; a topic on **installing** stands second; large models, texts in sharing and adopting, skills and where the
  program is are said where they belong.

Checked by: the guide's own test (`tests/guide.rs`: it does not speak of the build, every topic it points at is one,
and every call it shows names a command and gives it what it takes); the three builds (the workflow, run once on
GitHub on 2026-12-12, on the commit before the version was moved: macOS made a `.dmg`, Windows a `-setup.exe`, Linux
a `.deb` and an `.rpm`, and all three succeeded; the macOS application was also built here and run from outside the
checkout); a large model opens folded (`tests/large.rs`).

Limits, as built:

- **Nothing is signed with a developer's name**, and nothing is notarised. Each system asks before it opens the
  program the first time; the guide says what to do. Signing needs the owner's certificates, and is the owner's to
  decide.
- **Windows and Linux were built and not run.** There is no machine of either kind here: their packages come from
  the workflow, and nobody has opened one. On Windows a console window opens beside the program's window, because
  the one program is also its command line.
- macOS is packaged for Apple silicon only.
- **The package carries no project and no schema.** The two examples are in the repository and read PHASe from a
  checkout beside it.
- Nothing is published: there is no release and no way to update but to install the newer one over the old.
- The workflow packages, and does not run the tests: those need PHASe beside the repository and are
  `tools/check.sh`'s.
- **The budget counts, it does not measure.** A picture under it can still be wide: Northvale today, 57 things and 39
  links, is 6,900 points across when layered. The limits are the bench's, not a project's to set.
- Folding shuts every container, not the fewest that would do. A listing is not marked in a comparison. In a
  document, a picture that would be listed is not drawn, and the bench's line stands where it would be.
- "Text when folding is not enough" (§5.6) is answered as tables, which the bench already had, not as a third kind
  of answer.
- `render` writes a folded picture as it writes any other, and refuses a listed one with how to draw all of it.
- **Northvale left the Explorer's own things behind**: its exhibits, questions, routes, the legend's colourings and
  states over time. Gulliver warns of four statements PHASe 0.12 no longer declares; they are kept as written.

### After B8, from use (0.12.1, 2026-12-12)

The bench was used through `serve` in a browser from end to end on copies of Corner Clinic, a project made of a
folder, and Northvale; the code was read for readability; the documents were read against the program.

- **The stamp says which loading it is of** (`kernel::Edition`). Rule 5, "follows the files", had a hole: a
  variant whose folders change (the person's first change to a shared variant, or sharing) is loaded afresh, and
  Gulliver's count of rebuilds began again at the same number, so a page that asked for the stamp saw no change
  when another program had made that one. A test holds it (`tests/sharing.rs`).
- **`change` says what it added**, by its id in full, and the page selects it.
- **The page**: Find's list read; the bar in a narrow window; Escape on every sheet; a disabled button looking
  disabled; the bench's sentences with their names as code; a change not yet shared marked in the list; a line
  when a variant is shared or adopted; the guide's pointers as links. None of it is a rule: each is how the page
  shows what a command answered.

- **Comparing is behind a tick** (0.12.3), asked for by the owner so that its controls do not clutter the bar.
  Considered: (a) a tick like **Edit**, which reveals the controls; (b) hiding the controls only when there is
  nothing to compare with; (c) moving them into the Changes sheet. Built: (a), with (b)'s case shown as a tick
  that cannot be set. (c) was not taken: a comparison marks every view, so its switch belongs with the views, not
  in a sheet that covers them. The tick is no new state: it is ticked exactly when a version is being compared
  with. Ticking it compares with the first version `variants` lists in `compare_with` (common, for a variant), so
  the usual comparison is one click; the page chooses nothing of its own. Unticking stops the comparison. It is
  not remembered from one time to the next, as Edit is not.

Found and left, for the owner to place:

- Northvale's links that have ids of their own are listed in the library pane as things under "No package",
  where the pictures count them as links.
- A project made while its schema is missing opens with Gulliver's own words for the command line
  (`gulliver list`, `--library`), which mean nothing in the window.
- The refusal to share `draft` without a name says how to name it as a command's argument, in the page too.
- On a large project the library list opens with everything unfolded, and the texts are far down it.
- The code's long functions and the page's one large component (`Workspace`) were read and reported, and then, on
  the owner's word, restructured the same day: `Operation` as a model's or a schema's, each command's sentence said
  once as its documentation, the long functions split into their steps, and `Workspace` into hooks and parts.
  Nothing the bench does changed: every picture of both examples was drawn byte for byte as before.

## 13. Decisions

Taken by the owner on 2026-12-06, in answer to the first draft of this design.

| | decided |
|---|---|
| 1 | **The name is Gulliver Bench.** |
| 2 | **An element's package is its class's package.** Compacting gives one file for each id and package; "by package" groups the same way. |
| 3 | **My changes live in the project**, at `changes/<person>/`. |
| 4 | **A variant becomes common by Adopt** (§4.8): folded in, with the key being that common's regression tests are met or adjusted. |
| 4a | **It is called common, not main**: main would be confused with a repository's main branch, where every variant is too. Common may be a release candidate or the normative version. |
| 5 | **The text is a deterministic story of a model, in the order of the bands** (§6.1). An author, person or agent, then refines the Markdown. |
| 6 | **Folding into a shared variant is a merge like any other**: the later fold wins, and the bench shows what it overrules first. |
| 7 | **Corner Clinic is a small model in all of PHASe's core.** |
| 8 | **The bench can do only what Gulliver can do.** Taking away from a schema waits on Gulliver. |
| 9 | **One program.** |

Still open:

- **ELK's licence** is EPL-2.0, carried over undecided from Expert. It is linked, not changed. To be decided before anything is
  handed to anyone outside. **Decided 2026-12-20: ELK is kept, with a notice that says it is used, and the bench is Apache-2.0 as
  Gulliver is.** [docs/PUBLISHING.md](docs/PUBLISHING.md) §3 says what EPL-2.0's text asks for beyond the notice.

## 14. Left out of this phase, and where it is kept

Nothing here is lost; each is in a repository that stays as it is.

| left out | where it is | when it might return |
|---|---|---|
| Switching layers of common on and off | gulliver-expert, `bench.rs` | if comparing variants does not cover it |
| Accepting a draft into numbered files in `changes/` | gulliver-expert | replaced by variants and Adopt (§4.8) |
| The conversation pane in the window | gulliver-expert, `helper.rs`, `Helper.tsx` | after B7 |
| The source pool, scanning a document into a proposal, provenance | gulliver-expert, `sources.rs` | after B7, as functions of the agent |
| The query pane, tests and saved questions | gulliver-expert | after B3; the `query` command comes with the agent's face (B7) |
| Home, levels for people, pinned questions | gulliver-explorer, `expert/` | with serving and sign-in |
| Stories as stops on the map, Present, the frozen copy | gulliver-explorer, `expert/` | after B6, built on texts |
| Colourings by money or certainty, states over time | gulliver-explorer, `legend.rs` | with stories |
| A paper as model data: argument, exhibits, questions as tests, PowerPoint | gulliver-explorer, `explorer-server`, `tools/paper.py` | only if Markdown with links proves too little |
| Grids: ledger, comparison, roadmap, table | gulliver-explorer, `explorer-view` | when a view needs one |
| Serving, sign-in, roles, single sign-on | gulliver-explorer, `explorer-server` | the later phase |
| Git | nowhere | the later phase, or never |

## 15. Backlog

Asked for and not placed in a step. Each is kept here until the owner places it.

### For the bench

| asked | what | when it might come |
|---|---|---|
| 2026-12-12 | **Views made by asking**: a filter by boxes, by SPARQL or by a prompt, shown in any view and kept as a saved view in the person's own changes. | Q1, Select, built in 0.13.0: a filter on any view, by boxes, a query or a viewpoint. Q2, Keep, built in 0.14.0: saved views, in `views/` folders that go with a variant as texts do. Q3, Ask, built in 0.15.0: the skill `making-a-view`, and a saved view that says the words it was asked for as. Q4, Ask in the window, built in 0.16.0: an **Ask** box in the filter row; the bench runs Claude Code for the request and keeps no key. [docs/QUERY-VIEWS.md](docs/QUERY-VIEWS.md). Decided 2026-12-12: **Keep** writes no viewpoint; a schema's viewpoints are offered, and what a person keeps is a saved view. One decision is left for the owner: whether a new filter starts with what is around it |
| 2026-12-12 | **A served bench**: a login, a cookie, more than one project; no push of changes, since the page follows the files. | Designed, not built: [docs/SERVING.md](docs/SERVING.md), steps S1 to S5. Decided 2026-12-12: one program, `gulliver-bench serve --config`. Turned on 2026-12-19: a project is worked on as a git repository and people sign in with their git account; §13 of that file is the current design. The owner chose a codespace for each person; §14 says what was built for it in 0.16.1, what has not been tried, and what has to be public. It takes sign-in, sessions and single sign-on as the Explorer decided them. Decided 2026-12-20: **the bench stays a desktop program for now**; the options to host it on GitHub, AWS, Google Cloud and Azure, for one person and for many, are designed and not built in [docs/HOSTING.md](docs/HOSTING.md), steps H1 to H8 |
| 2026-12-20 | **A publishable repository**: the desktop bench as a repository that can be made public. | Done: [docs/PUBLISHING.md](docs/PUBLISHING.md), steps P1 to P8. The first is the owner's decisions: the licence, ELK, and whether the history is published whole. Decided 2026-12-20: Apache-2.0; ELK kept with a notice; PHASe read through Gulliver's repository sources and not from a checkout next door. **Public on 2026-12-21**, with its whole history; 0.19.1 is the first release |
| 2026-12-10 | **A project made by prompting**: point the bench at a folder of things (documents, sheets, models) and say what is wanted; the agent proposes the project file and its library, and the person agrees. | after B7, as a function of the agent; `new-project` (B2a) is what it would call |

### For Gulliver

Gulliver is used unchanged and is not changed from here; these wait to be carried to its own repository.

| asked | what |
|---|---|
| 2026-12-10 | **A library entry that names a repository**: in the library file, an entry gives a GitHub address and a version (a tag, a branch or a commit), like a line in a manifest. Gulliver fetches it into a local copy and reads from there, so PHASe at a stated version needs no hand-made checkout beside the project. Not to be done yet. **Gulliver has this since 0.16.2** (`github:` and `git:` sources, `gulliver fetch`, `gulliver.lock`); the bench's examples use it since 0.18.0 (docs/PUBLISHING.md, P3). |
| 2026-12-10 | **Replacing a class's description**: a later part's description of a class takes the place of an earlier one, or a part can take one away. Today Gulliver keeps every one, and the bench shows the last. |
| 2026-12-10 | **A check that says where**: a diagnostic that names the thing it is about, as data. Today it is in the words only, and the bench reads the id out of them. |
