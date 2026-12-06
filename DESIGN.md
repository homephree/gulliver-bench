# Gulliver Bench: the design

**A design to work through, written 2026-12-06. Nothing in this repository is built yet.** It is worked out from the owner's
proposal ([docs/PROPOSAL.md](docs/PROPOSAL.md)) and from what was learned building `gulliver-expert` and `gulliver-explorer`. Those
two repositories stay as they are; this one starts clean and takes from them only what §11 lists.

Where this design goes beyond the proposal, or reads it one way when it could be read another, §13 says so and asks.

## 1. What it is

One desktop program for a person working on Gulliver schemas and models, alone or in a team that shares a folder.

A person opens a project and can:

- look at a schema or a model as a laid-out picture, grouped by package;
- select a thing and read its properties and its links in the properties pane;
- with **Edit** on, change a property, add a property, a class or an element, and link things;
- make a **variant**, and **compare** any two variants;
- **share** a variant with the project, and **compact** a variant's changes into a few tidy files;
- read any view as **text**, and by editing that text make a Markdown document that links to the model;
- let Claude, or any other agent, read everything and change only that person's own changes.

Three ideas carry the whole design.

1. **Every change is in a variant.** The main model is never edited. A person who has not made a variant is working in their
   default one.
2. **A variant is a folder of files.** Yours is under your name. A shared one is in the project's `variants/` folder. Sharing
   moves files from the first to the second. There is no database and no hidden state.
3. **Every view has a picture and a text.** Both are made from the same data, so they cannot disagree. A text that someone edits
   becomes a document kept with the variant.

## 2. Words

| word | meaning |
|---|---|
| **project** | A directory with a project file. Everything below is inside it. |
| **project file** | `bench.yaml`: the project's title, where its Gulliver library is, where variants and people's changes are kept. |
| **library** | Gulliver's library file (`gulliver.yaml`): the schemas, models and tests that make up main. |
| **main** | What the library says, with nothing added. The bench never writes it. |
| **package** | Where a class sits in its schema (Gulliver's `package`; in PHASe, the concern). An element's package is its class's. |
| **variant** | A named set of changes on top of main: a folder of files read after main's. |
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
library: gulliver.yaml     # Gulliver's library file: what main is
variants: variants         # shared variants, one folder each
changes: changes           # each person's own changes, in a folder under their name
```

```
corner-clinic/
  bench.yaml               the project file
  gulliver.yaml            the library: main
  schemas/  models/        main's files; one file for each package, where that can be done
  texts/                   main's Markdown texts
  tests/                   main's tests
  variants/
    evening-opening/       a shared variant
      variant.yaml         its title, what it is for, who shared it and when
      delivery.model.yaml  its changes, compacted: one file for each id and package
      the-case.md          a text that belongs to it
  changes/
    kevinh/                one person's own
      draft/               their default variant
        variant.yaml
        0001-add-evening-clinic.model.yaml
        0002-set-opening-hours.model.yaml
      evening-opening/     their changes to a shared variant, not yet shared
        0001-add-a-risk.model.yaml
  guide/                   the project's own guide topics (optional)
```

The bench writes in two places only: `changes/<person>/`, and `variants/` when a person shares or compacts. A test holds it to
that (§8).

## 4. Variants and changes

### 4.1 What a variant is

Reading variant *V* as person *P* is reading three things in order:

1. main's library;
2. `variants/V/`, if *V* is shared;
3. `changes/P/V/`, if *P* has changes to it.

That is Gulliver's own rule: a scenario is a different library path. So a variant is checked, queried, drawn and compared by
Gulliver exactly as main is. Nothing is worked out "as if".

### 4.2 Every change is in a variant

Turning **Edit** on while looking at main puts the first change into the person's default variant, `draft`, moves them to it and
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
- Taking a class or a property **away** from a schema waits on Gulliver's schema verbs; §13.8.

### 4.4 Making and choosing a variant

**New variant** asks for a name and a line saying what it is for, and makes `changes/P/<name>/`. A selector at the top chooses
which variant is on screen: main, each shared variant, each of the person's own.

### 4.5 Sharing

**Share** moves the files of `changes/P/V/` into `variants/V/`, numbered after any already there, and writes `variant.yaml`. The
default variant is given a proper name when it is shared.

Once shared, anyone may change it. Their changes land in their own `changes/<them>/V/`, visible only to them, and **Share** folds
those in too. If a fold would overrule something another person put there (the same property of the same element), the bench
lists what would be overruled and asks before it writes. The later fold wins, which is Gulliver's rule for parts.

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

Any two of main and the variants can be compared. A comparison is three things, all from the two resolved graphs:

- **the list**: classes, properties, elements, links and texts added, removed and changed;
- **the picture**: the view on screen drawn for both, with what was added, removed and changed marked on it;
- **the checks**: what checks and tests pass in one and fail in the other.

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
| Map | model | elements in bands a room can read; a project's legend says which class sits in which band |
| Containment | model | elements nested by a chosen link |
| Neighbourhood | model | one element outwards, a step at a time |
| Trace | model | every path from these elements to those |
| Overview | both | everything as tiles, to find a way into something large |
| Matrix | both | which of these link to which of those, as a grid |
| **Text** | both | any of the above, written out (§6) |

Any view can be coloured by **where a thing is said**: main, the shared variant, or my changes.

### 5.3 By package

Every view can group by package: each package a container, its things inside. The library pane lists a schema or a model the
same way. Things whose class has no package sit under "No package".

### 5.4 Selecting

Selecting a thing, in a picture, a text or the library, fills the **properties pane**:

- what it is: its name, class, package and id;
- its properties, each with which file says it (main, the variant, or mine);
- its links out and its links in, each a click away;
- the texts that mention it.

In the picture the thing and its links are lit and the rest is dimmed. **Look around it** opens its neighbourhood.

### 5.5 Editing

With **Edit** on, the properties pane is where changes are made: change a value, add a property (to an element, one its class
allows; to a class, a new one), add a class or an element, link and unlink, remove. Each is one operation and one file (§4.3).
The picture is laid out again with the old order as a hint, so a change looks like a change and not a reshuffle.

## 6. Text

### 6.1 The text of a view

Every view can be read as text. It is written by rule from the view data, with no model provider involved: a heading for each
package or container, then each thing with its name, what kind of thing it is, its description, its properties, and its links as
plain sentences ("is met by Home First"). Every name is a link that selects the thing.

It is **streamed**: the text arrives in reading order as it is written, so a large model starts to read at once.

### 6.2 Editing it makes a document

Editing the text of a view makes a Markdown file in the variant, starting from what was on screen.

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
| **read anything in the project** | `library` · `read_file` · `describe` · `query` · `check` · `view` (as text or SVG) · `compare` · `guide` | main, every shared variant, that person's changes; Markdown too |
| **change that person's changes** | `write_file` · `change` (the operations of §4.3) | the path must be inside `changes/<person>/`; anything else is refused |
| **act for the person** | `variant_new` · `compact` · `share` | the same functions the window's buttons call |

- The limit on writing is in the bench, by path. It is not an instruction the agent is trusted to follow.
- Every write is answered with the variant's check, so the agent sees what it broke.
- It has no shell, no git and no way to write main. Everything it does is a file the person can read and remove.
- It is told the schema: a digest of every class and property, made by the bench from the resolved schema, and the skills
  written for Expert (querying, reading a check, proposing, the schema loop).

A conversation pane inside the window comes later (§14). The MCP face is first because it serves every agent at once.

## 8. The application

```
┌──────────────────────── gulliver-bench (one program) ────────────────────────┐
│  window: a React page in Tauri's web view. Draws what it is given. No rules. │
├──────────────────────────── one table of commands ───────────────────────────┤
│  bench-core   project, people, variants, changes, share, compact, compare,   │
│               text, checks, the guide, the agent's face.                     │
│               `kernel.rs` is the only module that touches Gulliver.          │
│  bench-view   view data → scene → ELK → SVG; text measured from the theme's  │
│               fonts; the matrix grid.                                        │
│  gulliver     linked in, unchanged (a sibling checkout, ../gulliver)         │
└──────────────────────────────────────────────────────────────────────────────┘
```

It runs on macOS, Windows and Linux through Tauri, as Expert does now.

```
gulliver-bench                         the window; opens the last project, or asks for one
gulliver-bench path/to/bench.yaml      the window on that project
gulliver-bench call <command> <json>   any row of the command table, answered as JSON
gulliver-bench render <view> --out f   a view as an SVG file
gulliver-bench mcp bench.yaml --as p   the agent's face
```

Rules of construction, each held by a test.

1. **One table of commands.** The window, `call` and `mcp` all read it. Nothing can be done one way and not another.
2. **The person is an argument of every command.** No command works out who is asking from the machine. That is what lets a
   server carry many people later without rewriting anything.
3. **The page holds no rules.** Every fact it shows came from a command; every picture arrives laid out.
4. **Two places to write** (§3). The test runs every command on a copy of the demo project and compares the folders.
5. **Follows the files.** A change on disk made by an editor or an agent is seen and drawn.
6. **No git.** The bench runs no version control in this phase.
7. **A feature is a command, a test and a guide topic.** A test fails for a command the guide does not mention.

**Later: serving and sign-in.** The same command table answered over HTTP behind a proxy, the person taken from the sign-in, and
`changes/<person>/` kept on the server. Rules 1 to 3 are there so that this is an addition, not a rewrite.

## 9. The guide

Documentation is in the program. A guide of short topics, one for each feature, opens from **?** beside the pane it explains,
and from the first page of a project. Topics are Markdown files compiled in; a project may add its own in `guide/`.

Topics for this phase: what this is · opening a project · the library and packages · views · selecting and the properties pane ·
editing · variants · sharing · compacting · comparing · text and documents · working with an agent · reading a check · where files
go.

## 10. Test projects

- **Corner Clinic** (new, invented, small): about twenty things in three packages, a schema small enough to read in one picture,
  one shared variant, one text. It is what the tests run on and what a new person opens first. It lives in `examples/`.
- **Northvale** (from the Explorer, large): brought across after B5, to try the bench at size and on PHASe.

## 11. What is carried over

Nothing is copied until the step that needs it. "As it is" means the file is taken and renamed; "reworked" means its ideas and
tests are kept and the code is written again to this design.

| from | what | lines | how |
|---|---|---|---|
| expert-core | `kernel.rs`: Gulliver linked in | 140 | as it is |
| expert-core | `views.rs`: resolving the catalogue's views | 707 | as it is, plus grouping by package |
| explorer-view | `graph/`: view data to ELK to SVG; `measure`, `theme`, `scene` | 1,100 | as it is, as `bench-view` |
| expert-core | `compare.rs`: the difference of two variants, the matrix | 223 | as it is |
| expert-core | `bench.rs`: layers, variants, drafts, operations | 1,026 | reworked: variants as folders, a file for each change |
| expert-core | `commands.rs`, `tools.rs`: the command table and the helper's tools | 876 | reworked into one table with the person as an argument |
| expert-core | `people.rs`: a person and where they were | 380 | reworked, smaller: a name and a last place |
| expert-core | `guide.rs`, `export.rs`, `digest.rs`, `legend.rs` | 867 | as they are |
| expert | the guide's topics, the skills | 14 + 8 files | rewritten to this design's words |
| expert/web | canvas, inspector, library, toolbar | 2,000 | reworked: one page, fewer panes |
| gulliver-expert | `main.rs`: `call`, `render`, `mcp` | 227 | as it is, in the one program |
| explorer | the paper's idea: prose that cites the model | | kept as Markdown with links (§6); the code is not carried |

New here, with nothing to carry: the project file, sharing as a fold, compacting with its proof, the text of a view, checked
links in Markdown, the agent's limit by path.

## 12. Order of building

Each step ends with something a person can use, and is not begun until the owner says. Each adds its guide topics.

| step | builds | ends with | checked by |
|---|---|---|---|
| **B0 Frame** | the workspace (`bench-core`, `bench-view`, the program), the project file, Corner Clinic, the check script | the window opens Corner Clinic and lists its library by package | the two-places test; one command reached from window, `call` and `mcp` |
| **B1 Look** | the catalogue's views, grouping by package, selecting, the properties pane with links | any schema or model looked at and walked through | a picture test for each view; the page holds no rules |
| **B2 Change** | my changes, the default variant, new variant, the variant selector, Edit, the operations, undo, checks | a model and a schema changed without touching main | each operation gives the same file every time; main unchanged |
| **B3 Share and compare** | sharing as a fold, changing a shared variant, the comparison in its three forms | two people (two names on one machine) working on one variant | a fold that would overrule is caught; the difference on the picture |
| **B4 Compact** | compacting to one file for each id and package, with the proof | a long variant made short | the two graphs are equal; a broken compaction writes nothing |
| **B5 Text** | the text of every view, streamed; editing into Markdown; links checked; "mentioned in" | a variant explained in a document that follows the model | a link to something removed is reported |
| **B6 Agent** | the MCP face: read all, write mine, the three functions; the digest and skills | Claude Code working on a variant beside the person | a write outside my changes is refused |
| **B7 Out** | packaging for macOS, Windows and Linux; the guide read through whole; Northvale brought across | something to hand to a colleague | the guide test; the three builds |

## 13. Decisions for the owner

Each has what I would do. None stops B0.

1. **The name.** The repository is `gulliver-bench`; earlier the same day you said to call the joined program Explorer. I have
   written "Gulliver Bench" throughout. *Say which.*
2. **What a package is for a model.** I have taken an element's package to be its class's package, so compacting gives one file
   for each id and package and "by package" groups the same way. In PHASe that is the concern, which is how Northvale's files are
   already cut. *Confirm, or say if a package should be something a model declares for itself.*
3. **Where my changes live.** In the project, at `changes/<person>/`, in plain sight. The other choice is outside the project
   (in the home directory), which keeps a shared folder free of other people's unfinished work. *I would keep them in the project:
   it is the shape a server needs later.*
4. **How a variant becomes main.** The proposal does not say. Without it main never changes. *I would add **Adopt** after B4: a
   shared variant, compacted, is folded into main's own package files by the same proof, and this is the one time the bench writes
   main.* It is not in the build order until you say.
5. **What "streaming" means for text.** I have read it as text written by rule, arriving in reading order, with no model provider
   involved. *If you meant prose written by Claude from the view, that fits as a function of the agent on top of this, and I would
   still build the rule-written text first.*
6. **Two people folding into one shared variant.** The later fold wins and the bench shows what it overrules first. *Enough for a
   shared folder; a server will need more.*
7. **The demo's schema.** Corner Clinic with a small schema of its own, so that the tests need nothing but Gulliver. The other
   choice is PHASe from the start, which ties every test to a sibling checkout that is still changing. *I would give it its own,
   and keep PHASe for Northvale.*
8. **Taking away from a schema.** Removing a class or a property needed Gulliver's schema verbs, which were not built at 0.14.7.
   *I will check 0.14.9 at B2 and report; until they exist the bench offers only what Gulliver can say.*
9. **One program.** Expert is two (the window, and a headless one). I have made it one, which is what the proposal asks and makes
   the agent's set-up one line. On Linux it means the headless forms need the window's libraries installed. *Acceptable.*
10. **ELK's licence** is EPL-2.0, carried over undecided from Expert. It is linked, not changed. *To be decided before anything
    is handed to anyone outside.*

## 14. Left out of this phase, and where it is kept

Nothing here is lost; each is in a repository that stays as it is.

| left out | where it is | when it might return |
|---|---|---|
| Switching layers of main on and off | gulliver-expert, `bench.rs` | if comparing variants does not cover it |
| Accepting a draft into numbered files in `changes/` | gulliver-expert | replaced by variants; see §13.4 |
| The conversation pane in the window | gulliver-expert, `helper.rs`, `Helper.tsx` | after B6 |
| The source pool, scanning a document into a proposal, provenance | gulliver-expert, `sources.rs` | after B6, as functions of the agent |
| The query pane, tests and saved questions | gulliver-expert | after B3; the commands exist from B1, the panes do not |
| Home, levels for people, pinned questions | gulliver-explorer, `expert/` | with serving and sign-in |
| Stories as stops on the map, Present, the frozen copy | gulliver-explorer, `expert/` | after B5, built on texts |
| Colourings by money or certainty, states over time | gulliver-explorer, `legend.rs` | with stories |
| A paper as model data: argument, exhibits, questions as tests, PowerPoint | gulliver-explorer, `explorer-server`, `tools/paper.py` | only if Markdown with links proves too little |
| Grids: ledger, comparison, roadmap, table | gulliver-explorer, `explorer-view` | when a view needs one |
| Serving, sign-in, roles, single sign-on | gulliver-explorer, `explorer-server` | the later phase |
| Git | nowhere | the later phase, or never |
