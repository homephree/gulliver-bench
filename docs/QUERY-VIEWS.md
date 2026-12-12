# The next phase: views you make by asking

**A design to work through, written 2026-12-12 at the owner's asking.** It follows [DESIGN.md](../DESIGN.md), keeps
its rules, and uses its words. **Q1, Select, is built (0.13.0)**, **Q2, Keep (0.14.0)**, **Q3, Ask (0.15.0)** and **Q4, Ask in the
window (0.16.0)**: §12 to §15 say what was built and where it differs from what is written here. Of what section 9 leaves to the
owner, Q2 took the recommended answer to the first and the fourth; they can still be changed.

## 1. What is asked for

> A filter/query view that creates a view across packages: either the normal search boxes (instances of xyz), or a
> SPARQL query, or a prompt. It creates a view in my local changes. I can then edit the view, or select it again from
> the list.

So a person can say **which things** they want to see, in one of three ways, look at them in any of the bench's views,
**keep** that as a named view in their own changes, and come back to it.

## 2. The answer to "do views need SPARQL?"

**Yes, and it is a small addition, because of where it goes.**

Today a view always starts from everything a schema or model holds (`kernel.view`), and then one of the catalogue's
views arranges it: flow, map, table, text and the rest. What is missing is a step before that: **a selection**, which
says which things are kept.

```
            ┌─ selection (new) ─┐
library ──▶ │ which things?     │ ──▶ the view (flow, map, table, text…) ──▶ picture / words / tables
            └───────────────────┘
```

- The selection is applied **once, before any view**, so every view in the catalogue works on it unchanged. There is
  no new "query view" beside flow and map: there is flow *of a selection*, the table *of a selection*, the text *of a
  selection*.
- A selection is one of three kinds (§3). SPARQL is one of them.
- **Gulliver is not changed.** It already runs a SELECT over a schema or model (`query`, which the bench has had since
  B7), and its own `view --select` draws the things a query binds to `?e`. The bench does the same: runs the query,
  keeps the things bound to `?e` (or the first variable), and gives those to the view.

One thing is new in kind: a view made from a SPARQL query has the query's **own rows** to show. So the catalogue gains
one view, **Rows**: the query's answer as a table, a column for each variable, where each cell that is a thing selects
it. It is offered only when the selection is a query.

## 3. A selection

A selection keeps things. Links are drawn between the things kept, as Gulliver does it: a link needs both its ends.

| kind | says | read by |
|---|---|---|
| **by form** | classes (each with its descendants) · packages · a text some property holds · a link the thing has or lacks · within *n* steps of a thing | the bench, from what it already reads |
| **by query** | a SPARQL SELECT; the things bound to `?e` are kept | Gulliver, as `query` asks it |
| **by viewpoint** | the id of a Gulliver viewpoint on the library | Gulliver's own rule for viewpoints |

- **By form** is "the normal search boxes". Its words are Gulliver's viewpoint words where they exist (`types`,
  `packages`, `relationships`), so a form selection that uses only those can be written out as a viewpoint file.
- **By viewpoint** costs almost nothing and is worth having: PHASe already carries a viewpoint for each of its
  packages (`phase-operations` and the rest), and the bench does not offer them today.
- **Around it**: a selection may ask for the things one step away to be drawn too, faded, so what is selected is seen
  in its setting. The picture already has a faded look.
- A selection is of **one schema or model**, which for a model includes what it imports. A view across two models
  that do not import each other is not possible: Gulliver reads one id at a time.

## 4. The prompt

**A prompt makes a query. The query makes the view.** A model is never asked when a view is drawn.

That keeps the rule the text story has (the same model gives the same answer), and it means a prompt's result can be
read, corrected and kept. The saved view records the prompt as where it came from.

There are two ways to get from words to a query, and they are different amounts of work:

1. **Through the agent, which exists.** Claude Code, beside the window, is asked in its own conversation: "a view of
   every service nobody staffs". It reads the schema's digest, tries the query with `query`, and keeps the view with
   the new `save-view`. The window shows it within three seconds, in the list. This needs one skill
   (`making-a-view`) and the commands of §6, and nothing else.
2. **A box in the window.** The person types the prompt in the bench. The bench then has to ask a model itself: it
   needs a provider, a key, and somewhere to keep it. DESIGN.md §14 left the conversation pane out for that reason.
   If it is wanted it is the last step (§8, Q4), and it is the owner's to decide.

Either way the bench **runs the query before it keeps it**: a query that names something that occurs nowhere is shown
with Gulliver's warning, and one that finds nothing says so.

## 5. A saved view

A saved view is a small file, as a text is. It is "in my local changes" exactly as texts are.

```
changes/kevinh/draft/views/unstaffed-services.view.yaml     mine
variants/longer-hours/views/unstaffed-services.view.yaml    shared with the variant
views/unstaffed-services.view.yaml                          common's
```

```yaml
title: Services nobody staffs
about: What the evening clinic would have to find people for.
of: model:@corner-clinic            # the schema or model it is a view of
select:                             # one of: form, query, viewpoint
  query: |
    SELECT ?e WHERE {
      ?e a default:Service .
      FILTER NOT EXISTS { ?s a default:Staff ; default:delivers ?e }
    }
around: 1                           # optional: draw what is one step away, faded
show: flow                          # which of the catalogue's views it opens in
set: { group: package, direction: RIGHT }   # what `view` takes, as the person left it
prompt: every service nobody staffs  # optional: the words it was made from
```

(The query's names are for illustration; the real ones are the schema's.)

- **Of files of one name the nearest stands**: mine, then the shared variant's, then common's. That is the rule for
  texts, and the same code.
- **It moves with the variant**: `share` carries it into the shared variant, `adopt` makes it common's, and
  `saved-views` says of each whether it was added to or changed from common's.
- **It is run on whatever version is on screen.** The same saved view of common and of a variant shows what each
  holds, and **Compare** marks the difference, as it does for any view: the selection is applied to both sides.
- **It is checked.** A form that names a class, a package or a link that is no longer there, or a query Gulliver
  cannot read, is reported with the file, beside the model's own check and the texts' links.
- **A text can show it**: `![Who is unstaffed](view:saved/unstaffed-services)`, drawn each time the text is read.
- **The stamp covers it**, so a view an agent writes appears in the window.
- The file is not RDF and Gulliver does not read it. Whether Gulliver lists a `*.view.yaml` in a variant's folder
  as a file it passed over is the first thing to find out when building (§10).

## 6. Commands

A feature is a command, a test and a guide topic (DESIGN.md §8, rule 7).

| command | does |
|---|---|
| `view` gains `select`, `around` and `saved` | a view of a selection, tried without keeping it; or a saved view by name. The answer says how many things the selection kept, of how many, and any warning |
| `selectable` | what the form may offer for a schema or model: its classes by package, the links its things have, the viewpoints that apply. The page's form holds no rule |
| `saved-views` | the saved views of a version: each with whose it is, what it is of, and what is wrong with it |
| `save-view` | writes one into the person's own changes to the variant (`draft`, when asked of common), as `new-text` does. It runs the selection first |
| `remove-view` | takes away the person's own file. A shared or common view is not removed this way |
| `changes`, `check`, `share`, `adopt`, `compare`, `stamp` | each takes saved views into account, as it does texts |

`render` takes `saved` as `view` does, so a saved view is an SVG or Markdown from the command line. `mcp` offers all
of it: it stays within the project.

The bench still writes in two places only. A saved view is written in `changes/<person>/`, and reaches `variants/`
by `share` and common by `adopt`.

## 7. In the window

```
 Corner Clinic  ◀ ▶  [draft ▾] New variant…  ☐ Edit  Changes  ☐ Compare   [Find]              kay  Open…  ?
 ┌ LIBRARY ─────────┐  model corner-clinic   View [Flow ▾]  Group by [Package ▾] …   ☑ Filter
 │ ▾ Models (1)     │  ┌ Filter ────────────────────────────────────────────────────────────────────────┐
 │   corner-clinic  │  │ (•) Boxes   ( ) SPARQL   ( ) Viewpoint                 7 of 26 things           │
 │ ▾ Schemas (1)    │  │ Class [Service ▾] [+]   Package [any ▾]   Says [evening      ]   ☐ and around it │
 │ ▾ Views (2)      │  │                                              [Keep as a view…]  [Clear]          │
 │   Unstaffed serv…│  └──────────────────────────────────────────────────────────────────────────────────┘
 │   Evening only + │   (the picture, the table or the text of what was kept)
 │ ▾ Texts (1)      │
```

- **Filter** is a tick in the view's row, as **Edit** and **Compare** are ticks in the bar. Unticked, nothing of it
  shows and the view is of everything.
- Ticked, a row opens with the three kinds. **Boxes** are choices the bench offers. **SPARQL** is a box to type in,
  with the query's warnings under it and the view **Rows** to read its answer. **Viewpoint** is a list.
- The count ("7 of 26 things") is the bench's answer, updated as the person chooses.
- **Keep as a view…** asks for a title and writes it. It then appears under **Views** in the library, between the
  schemas and the texts, marked as added while it is only mine.
- Choosing a saved view in the list opens what it is of, in the view it was kept in, with the Filter row filled in.
  Changing anything and choosing **Keep** again writes the person's own file over it; a shared one is left, and mine
  stands in front of it, as with a text.
- When a picture is over the budget and is drawn folded, its line offers **Filter…** beside **Draw all of it**. A
  selection is the better answer to a model too large to read.

## 8. Order of building

Each step ends with something a person can use, and is not begun until the owner says.

| step | builds | ends with | checked by |
|---|---|---|---|
| **Q1 Select** | `select` and `around` on `view`, the three kinds, `selectable`, the view **Rows**; the Filter row in the page, not yet kept | any view of a chosen part of a model, from the window, `call`, `render` and `mcp` | each kind keeps what it says; every view of the catalogue draws a selection; a selection of a variant is compared |
| **Q2 Keep** | the file, `saved-views`, `save-view`, `remove-view`; **Views** in the library; edit and keep again; with `share`, `adopt`, `compare`, `check`, `stamp`; a saved view in a text | a view kept, found again, shared and adopted | nearest stands; written only in my changes; a view that names what is gone is reported |
| **Q3 Ask** | the skill `making-a-view`; the prompt recorded; the guide | Claude Code asked in words, and the view appearing in the window | a view the agent keeps runs, and says where it came from |
| **Q4 Ask in the window** (if wanted) | a prompt box; a provider and its key | the same, without leaving the bench | to be designed when decided |

Q1 and Q2 together are the phase as asked. Q3 is small once they are there.

## 9. For the owner to decide

1. **What it is called.** DESIGN.md already defines a *view* as "what to select, how to lay it out", so this design
   says **saved view**, and **Views** in the library. The catalogue's flow, map and table stay "views" too, which is
   two meanings of one word. The other choice is a word of its own for the kept thing: *lens*, or *selection*.
   Recommended: **saved view**.
2. **The prompt: through the agent only (Q3), or also a box in the window (Q4).** Q4 means the bench asks a model
   itself, which it has never done. Recommended: build Q1 to Q3, use them, then decide.
3. **Around it, by default.** Whether a new filter starts with the things one step away drawn faded. Recommended: off,
   one tick to turn on.
4. **Removing.** No command removes a file today except `undo`. A list of views that only grows is a nuisance, so
   this design adds `remove-view` for the person's own. Recommended: yes; and the same for texts, which have the same
   limit.
5. **Viewpoints as files.** Whether **Keep** should be able to write a Gulliver viewpoint (`*.viewpoint.yaml`) when
   the selection is only classes, packages and link types, so the view also works in Gulliver without the bench.
   Recommended: not in this phase; the words are kept the same so it can be added.

   **Decided, 2026-12-12: left as it is.** Gulliver 0.17.3 gave viewpoints a query, tests and a setting, so a
   viewpoint can now say most of what a saved view says, but not a view about a named thing (`near`, `steps`), and
   its words differ (`types` for `classes`; `source` and `target` for `leaves` and `arrives`). So the two stay
   apart: where a schema brings viewpoints the bench offers them, as the filter has since Q1, and what a person
   keeps is a saved view. **Keep** writes no viewpoint.

## 10. What is not known yet

- **Whether Gulliver passes over `*.view.yaml` quietly.** A variant's folder is on the library path. If Gulliver
  reports the file as one it could not read, the views go in a place it does not look, or take another ending. To
  be tried first in Q2.
- **A class's package in a query.** Known: a class has `gul:package`, as the skill `querying` says, so a query
  asks for a package through the class.
- **Cost.** Measured in Q1 on Northvale's largest model (200 things): a table of everything 0.18 s, of a selection
  by form or by query 0.21 s, from the command line with the library loaded each time. Nothing is kept between
  views, and nothing needs to be.
- **What the budget counts.** Confirmed in Q1: what is kept. Northvale's flow is folded whole, and drawn open once
  a filter keeps few enough.

## 11. What stays as it is

Common is never written but by Adopt. The page holds no rule: what the form offers, what a selection kept and what is
wrong with a saved view are all answers to commands. Gulliver is used unchanged. There is no git, and nothing is
licensed in. A model is asked nothing when a view is drawn.

## 12. Q1 as built (0.13.0)

Built as §2 to §4 and §6 to §7 say, with these differences and additions:

- **The form** takes `classes`, `packages`, `says`, `has`, `lacks`, `near` and `steps`. A link is asked for by its
  name and by which end of it the thing is at (`either`, `leaves`, `arrives`), which §3 did not say and "the services
  nobody owns" needs. Everything said must hold; several classes or packages mean any of them.
- **A name nothing answers to keeps nothing and says so**, as a warning in the answer: a class, a package or a link
  in a form, and Gulliver's own warning for a query. A query whose things are not things of the target says that.
- **A viewpoint keeps the links it names**, as well as the things: Gulliver's own answer is used for both.
- **A comparison is of the things the selection keeps in either version.** A thing that is in both versions and
  matches only one is not called added or removed: it is left out of the one it does not match.
- **`selectable` does not list properties.** **Says** looks in every property, so the form has no need of them.
- **The setting is a picture's.** `around` draws what is so many links away, faded; words, tables and the matrix are
  of what was kept.
- **The filter is not remembered** from one time the program is opened to the next. Keeping one is Q2.
- **Corner Clinic's library now reads PHASe's viewpoints**, so there is something to choose under Viewpoint.
- **Rows through `render`**: `render` writes pictures and words, and Rows is a table, so it is refused as the table
  view is. `call view` answers it.

Where it is: `views/select.rs` (the three ways, and what was kept), `views/rows.rs`, `Kernel::through` and
`Kernel::viewpoints`; in the page `Filter.tsx`; `tests/selecting.rs`; the guide topic *Filtering*.

## 13. Q2 as built (0.14.0)

Built as §5 to §7 say, with these differences and additions:

- **The two decisions Q2 needed were taken as recommended** (§9, 1 and 4), the owner having said "do Q2" without
  choosing: the kept thing is a **saved view**, under **Views** in the library; and `remove-view` takes away a view
  of the person's own. Removing a text was not added.
- **Gulliver passes over `*.view.yaml` quietly** (§10): a variant's folder with a `views/` folder in it is read as
  before, and nothing is listed as skipped. So saved views lie beside texts.
- **`save-view` takes the view as `view` takes it**, as `view`, with a `title`. The bench takes it apart into the
  file's `of`, `select`, `around`, `show` and `set`; `variant` and `against` are not kept. Read back, the file is
  what `view` is asked, and is checked by reading it as `view` does.
- **`view` with `saved` needs no `target`.** Whatever else the call says stands in place of what the view kept, so a
  saved view is shown in another view, or compared, without being changed.
- **`saved-views` answers `ask` for each view**: what to give `view`, with the version. The page opens a view from
  it and fills the Filter row in, and holds no rule about the file.
- **A view of the person's own of the same name is written over**, and the answer says `replaced`. The page keeps
  the name when the title is not changed.
- **A view of everything can be kept** by a call: `select` may be left out. The page keeps from the Filter row.
- **A selection that keeps nothing is not a problem.** What is reported is a file that cannot be read, a view of
  what is not in the version, a view the catalogue does not have, and a selection that names what nothing answers
  to or cannot be run.
- **`compare` says nothing of saved views**, as it says nothing of texts: `saved-views` says of each whether it was
  added to or changed from common's.
- **In a text** a saved view is `view:saved/<name>`; one that is not there is a problem of the text.
- **Views in the library is not shown while there are none.**

Where it is: `saved.rs`, `layers.rs` (what texts and saved views share); in the page `Library.tsx`, `Filter.tsx`,
`picture.ts`; `tests/saving.rs`; the guide topic *Saved views*.

## 14. Q3 as built (0.15.0)

Built as §4 (the first way) says. It is small, as §8 expected:

- **The skill `making-a-view`**: find what the view is of; say which things, by a form where a form can say it
  (a person can then change it in the boxes), by a viewpoint, or by a query; try it in the table and read
  `selected` and the rows; choose how it is shown; keep it with `save-view`, giving the person's words as
  `prompt`; say what was done.
- **The prompt is recorded and shown.** `save-view` had `prompt` since Q2. The page now shows it under the filter
  of a saved view that has one, as **Asked for as:**, and in the library's tooltip; kept again from the page, the
  view keeps it.
- **An agent is told** of `saved-views` and `save-view` when it connects, and the skill is in its list.
- **No new command.** The agent needs `selectable`, `query`, `view`, `views` and `save-view`, which were there.
- **Not tried with a model.** The steps the skill gives were run by hand over `mcp`, and the test keeps a view as
  an agent would. No agent was run against it in building.

Where it is: `skills/making-a-view.md`; in the page `Filter.tsx`, `Workspace.tsx`; `tests/saving.rs`
(`a_view_made_by_asking_runs_and_says_where_it_came_from`); the guide topics *Working with an agent* and *Saved
views*.

## 15. Q4 as built (0.16.0)

The owner said to build it. §4 said a box in the window needs "a provider, a key, and somewhere to keep it". It was
built so that it needs none of the three:

- **The provider is Claude Code**, the program the person already has and is signed in to. The bench runs `claude`
  once for a request, with no terminal (`--print`), and keeps no key and asks no model itself. Another program can
  be named in `GULLIVER_BENCH_ASKER`; it is run the same way.
- **It is Q3 again, started by the bench.** The agent is attached to this bench's own MCP face for the same person
  (`--mcp-config`, `--strict-mcp-config`), told the request, the variant and what the person is looking at, and
  told to follow the skill `making-a-view`.
- **It is held to making a view.** No built-in tool (`--tools ""`), and of the bench's tools only those that read
  and `save-view` (`--allowedTools`). It cannot change a model, share, adopt, or write a file.
- **Two commands**, neither offered to an agent: `ask` starts the agent and answers at once with a number (or, with
  `wait`, when it has finished); `asked` says how the request is going. The bench's one thread is not held while
  the agent works.
- **What was kept is not taken from what the agent says.** It is the person's own saved views that are new or
  written again since the request began.
- **In the page**: a fourth way in the filter row, **Ask**. While the agent works the row says so; when it has
  kept a view the page opens it, in the variant it was kept in, with what the agent said at the foot.
- **Limits**: five minutes, then the agent is stopped. It asks nothing back. An agent still at work when the bench
  is closed is not stopped, and may keep its view afterwards.

Tried with Claude Code itself, five times on Corner Clinic: four answered in 15 to 35 seconds, by boxes where
boxes could say it and by a query where they could not; one took over three minutes, for a reason not found.

Where it is: `ask.rs`; in the page `Filter.tsx`, `Workspace.tsx`; the program's `tests/program.rs`
(`asked_in_words_the_bench_runs_an_agent_and_says_what_it_kept`, with a stand-in for the agent); the guide topic
*Asking for a view*.

Of §9, decisions 3 (around it, by default) and 5 (viewpoints as files) are still the owner's.
