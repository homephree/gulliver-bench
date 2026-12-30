# Changes to Gulliver Bench

The bench is versioned by [Semantic Versioning](https://semver.org). What counts as its public face, and when each
number moves, is in CLAUDE.md under "Versions". Newest first.

## 0.19.2 (2026-12-30)

- Fixed: on Linux the bench was built from `zbus` 5.19.0, which a single message with an unknown header field
  could cut off from D-Bus ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)). The bench
  uses it for one thing, showing a file in the file manager (`reveal`). It is built from 5.19.2 now. On macOS and
  Windows the bench never had it.
- Changed: `field-offset` 0.3.8, since 0.3.7 was withdrawn. Nothing the bench answers has changed.

## 0.19.1 (2026-12-21)

The repository is public (docs/PUBLISHING.md, P8).

- Changed: the guide's *Installing the program* says where each version is, and how to tell that there is a newer
  one.
- Changed: the check of advisories runs each week.
- Changed: what the bench is built from is brought up to date: `walkdir` 3, `serde-saphyr` 3 and `opener` 0.9;
  Vite 8, TypeScript 7 and the React plugin 6 for the page; the workflows' actions at their newest. Nothing the
  bench answers has changed. The two advisories in `quick-xml` that were set aside at 0.19.0 are gone with it.
- Fixed: a test asked for a checkout of PHASe beside the repository, which nobody else has. It takes PHASe from
  the fetched library.

## 0.19.0 (2026-12-20)

Checked by itself, and looked at for safety (docs/PUBLISHING.md, P5).

- Fixed: **`serve` answered a call sent by a page of another site.** Any page open in the same browser could make
  a served bench act, though it could not read the answer. Such a call is now refused (`403`): a call is answered
  from the bench's own page, or from a program that is no browser, such as `curl`.
- Changed: the window has a content security policy. It loads its own files only.
- Changed: `serde_json` is 1.0.157, which closes three advisories. Two in `quick-xml`, which comes with Gulliver,
  are set aside in `deny.toml` with the reason.
- Added: `SECURITY.md`; a workflow that runs the check (skipped while the repository is private); a workflow for
  the advisories; updates to dependencies proposed by GitHub. Every action is named by its commit.

## 0.18.1 (2026-12-20)

What is in it (docs/PUBLISHING.md, P4).

- Changed: the start page's hints for a folder and a project no longer show a Mac's path; the message for a path
  not given in full shows one of the system the program runs on; the guide's *Opening a project* says how a folder
  is written on Linux, a Mac and Windows.
- Added: `examples/corner-clinic/README.md`, which says the example is invented and that `gulliver fetch` comes
  first.
- Changed: a person's own changes in an example (`examples/*/changes/`) are not kept in the repository.

## 0.18.0 (2026-12-20)

It stands alone (docs/PUBLISHING.md, P3): a clone builds, with no checkout beside it.

- Changed: **Gulliver is fetched by cargo** from its own repository, at the tag `v0.17.3`, and no longer read from
  `../gulliver`. To build against a Gulliver of your own, see the README.
- Changed: **both examples read PHASe from its repository at `v0.13.0`**, as a source in `gulliver.yaml`, and no
  longer from `../phase`. **Run `gulliver fetch` once in an example's folder before opening it**; it needs
  Gulliver's own program, 0.16.3 or later. `gulliver.lock` is committed with each.
- Changed: a file of the library in a fetched repository is named by its source and version, as Gulliver names it
  (`phase@v0.13.0:schemas/core/element.schema.yaml`), in `library`, in a selected thing's properties and
  everywhere a file is named. `read-file` reads one by that name.
- Changed: the codespace image carries Gulliver's own program, and this repository's codespace fetches with it.
  **The image has to be made again before a new codespace here will start.**
- Changed: `tools/check.sh` fetches PHASe with the `gulliver` on the path, or the one `GULLIVER` names, and no
  longer looks in `../gulliver/target`.
- Added to the guide: a library that names a repository (*Opening a project*), `gulliver.lock` and
  `gulliver.local.yaml` (*Where files go*), and fetching in a codespace.

## 0.17.0 (2026-12-20)

The licence and the notices (docs/PUBLISHING.md, P2). The owner decided on 2026-12-20: Apache-2.0, as Gulliver is,
and ELK kept with a notice.

- Added: the bench is licensed under the **Apache License 2.0**: `LICENSE`, and `license` in the manifests. It
  said `UNLICENSED` before.
- Added: `NOTICE`, which says that ELK is built in, unchanged, under the Eclipse Public License 2.0, and where its
  source is; and that licence's text, `LICENSES/EPL-2.0.txt`.
- Added: the guide's topic **Licences**: the bench's licence, ELK's, and every package the lock files name with the
  licences it is offered under. It is written by `tools/licences.mjs` and compiled into the program, so every copy
  of the program carries both licences' texts.
- Added: `deny.toml`. The check fails for a dependency under a licence that is not allowed, or from somewhere
  other than crates.io. EPL-2.0 and MPL-2.0 are allowed for the packages that have them today, by name.
- Changed: `tools/check.sh` needs `cargo-deny` installed.
- Added to the README: what building needs, the three folders side by side, every step by hand for a system with
  no shell, and what `gulliver fetch` is for.

## 0.16.3 (2026-12-20)

- Fixed: a view that starts from one thing (Neighbourhood, Trace, Around a class) kept the thing it was first drawn
  from. Selecting another thing, in the picture, in the list or in the properties pane, now draws it again from
  that thing, so a person can walk from thing to thing.

## 0.16.2 (2026-12-20)

The first codespace (docs/SERVING.md §14). The program itself is unchanged.

- Fixed: in a codespace the bench was not left running. The start script ended as soon as it had started the
  program, and the codespace stopped the program with it. The script now stays until the program has said where
  it is, and fails aloud if it does not.
- Added: an SSH server in this repository's own codespace, so that it can be looked into from a command line.

## 0.16.1 (2026-12-19)

Working on a project in a browser, on a machine GitHub makes from its repository (docs/SERVING.md §13, §14). The
program itself is unchanged.

- Added: `codespace/`, what a codespace needs: the image with the program in it, the script that serves a project
  there for the codespace's GitHub account, and a `devcontainer.json` for a project to copy.
- Added: `.devcontainer/devcontainer.json`, so a codespace on this repository opens Corner Clinic.
- Added: the workflow **Codespace image**, run by hand. It builds the program for Linux, starts it with no screen,
  and pushes the image to this repository's packages, private until its owner says otherwise.
- Added: the guide topic *In a codespace*.
- The workflow has been run: the program starts on Linux with no screen, and the image is made. No codespace has
  been opened yet.

## 0.16.0 (2026-12-12)

Q4 of the phase after B8 (docs/QUERY-VIEWS.md): asking for a view in words, in the window.

- Added: **Ask**, a fourth way in the filter row. Say what you want to see; the bench runs Claude Code, which
  finds the filter that says it and keeps it as a saved view of your own, and the page opens it.
- Added: the commands `ask` (starts an agent on a request; `wait` to have it answer when finished) and `asked`
  (how a request is going). Neither is offered to an agent.
- The bench asks no model itself and keeps no key: it needs Claude Code installed and signed in, or another
  program named in `GULLIVER_BENCH_ASKER`. The agent is given only the tools that read, and `save-view`.
- Added: the guide topic *Asking for a view*.

## 0.15.1 (2026-12-12)

- Added: **a map without a legend**. A project that names no legend has a map whose bands are the packages, a
  package whose things point at another's above it. The view no longer refuses.
- Added: **every model together**. `library` answers `together` (`model:@all-models`) where there is more than one
  model, and the heading **Models** in the window shows it. It is a model that imports each of the others, made by
  the bench outside the project; every view, the filter, `query` and a saved view take it. A large one opens folded
  or listed, as any large model does. It is not changed: `change` refuses it.

## 0.15.0 (2026-12-12)

Q3 of the phase after B8 (docs/QUERY-VIEWS.md): a view made by asking an agent for it in words.

- Added: the skill `making-a-view`: how an agent turns a request into a selection, tries it, and keeps it with
  `save-view`, giving the person's words as `prompt`.
- In the page: a saved view made by asking says **Asked for as:** and the words, under its filter and in the
  library's tooltip. Kept again from the page, it keeps them.
- Changed: an agent is told of `saved-views` and `save-view` when it connects.
- Changed: the examples follow PHASe 0.13, which retired `Problem`. Corner Clinic's problem is a Condition that
  hinders its objective, and its map's second band is "What they need, and what bears on it". Northvale's six
  problems are Conditions; its test tells them from other conditions by their ids.

## 0.14.0 (2026-12-12)

Q2 of the phase after B8 (docs/QUERY-VIEWS.md): a filtered view kept under a name.

- Added: a **saved view**, a file `<name>.view.yaml` in a `views/` folder: common's, a shared variant's, or among a
  person's own changes. Of views of one name the nearest stands, as with a text.
- Added: the commands `saved-views`, `save-view` and `remove-view`.
- Added: `view` and `render` take `saved`, a saved view's name. `target` need then not be given, and whatever
  else is said stands in place of what the view kept.
- Added: a text shows a saved view as a picture, `![…](view:saved/<name>)`.
- Changed: `check` and `changes` answer `views`, what is wrong with the version's saved views; `share` carries a
  person's saved views into the shared variant; `adopt` makes the variant's common's; `stamp` moves when one is
  written. A project file may say `views`, where common's are.
- In the page: **Views** in the library, **Keep as a view…** in the filter's row, and **Remove** beside a view of
  your own. The guide topic *Saved views*.

## 0.13.2 (2026-12-12)

- Added: `adopt` looks for ids that clash. An id the variant gives a new element, which another variant the person
  can read gives one too, is listed in the answer's `clashes`, and nothing is written: the outcome is `ids-clash`.
  `clash: adopt` adopts all the same.
- In the page, the ids and the variants are listed under **Adopt into common**, with **They are the same things:
  adopt**.

## 0.13.1 (2026-12-12)

- Added: `change-class`, an operation on a model: the selected element becomes one of another class and keeps its
  id, values and links.
- Added: `rename`, an operation on a model: an element is given another id, and its values and links go with it.
  `compare` and the pictures show one element whose `id` changed.
- Added: the command `suggest-id`, which proposes an element's id from its class and name. The Add form fills the
  id in from it, and it can be written over.
- Added: `change` answers `elsewhere`: the other variants that have given a new element the same id.
- Changed: an id an element had before it was removed is said to have been removed when it is refused.
- In the page, with Edit on: **Its class** and **Its id** under the selected element.

## 0.13.0 (2026-12-12)

Q1 of the phase after B8 (docs/QUERY-VIEWS.md): a view of only some of the things.

- Added: `view` takes `select`, which says which things are kept, one of three ways: `{"form": …}` by class,
  package, text, links and nearness; `{"query": …}`, a SPARQL SELECT whose `?e` is kept; `{"viewpoint": …}`, one of
  Gulliver's viewpoints on the library. Every view shows the selection, and compares it. `around` draws what is so
  many links away as well, faded, in a picture. The answer says how much was kept, as `selected`, with warnings.
- Added: the view `rows`, what a query answers as a table. The catalogue marks it `of_a_query`.
- Added: the command `selectable`: the classes, packages, links and viewpoints a selection of a target can name.
- Added: **Filter**, a tick in the bar above a view, with a row for the three ways; and **Filter…** on the line
  above a picture that was folded for its size. The guide topic *Filtering*.
- Changed: Corner Clinic's library reads PHASe's viewpoints.
- Every answer of `view` has a new field, `selected`, which is null without a selection. Nothing else it
  answered has changed.

## 0.12.3 (2026-12-12)

- Changed: comparing is behind a tick in the bar, **Compare**, as editing is behind **Edit**. Unticked, the bar
  shows the tick alone. Ticked, the version on screen is compared with the first the bench lists for it (common,
  for a variant), and the box that names another and **Differences** appear. With nothing to compare with, the
  tick cannot be set and says why.
- Changed inside, with nothing the bench does changed: the long functions and the page's one large component are
  restructured (DESIGN.md, "After B8"). The JSON Schema of `change`'s `change` is now `anyOf` a model's operations
  and a schema's, where it was one `oneOf` of them all; it takes what it took.

## 0.12.2 (2026-12-12)

- Fixed: `gulliver-bench call` panicked when what read its answer stopped reading (`| head`). Every form now ends
  quietly then.
- Checked: every option of the command line, right and wrong. `--version` says the version of the program that is
  run: the one on a terminal's path is whatever `tools/install.sh` last installed, and was a week old.

## 0.12.1 (2026-12-12)

From use: the bench used through `serve` from end to end, the code read for readability, the documents read
against the program.

- Fixed: the page did not follow a change made by another program (an agent, the terminal) when it was the
  person's first to a variant, or the one that shared it: the Share button did not come, and the lists were
  stale. `stamp` was Gulliver's count of rebuilds for one loading of a variant, and a variant whose folders
  change is loaded afresh, which began the count again at the same number. A stamp now says which loading it is
  of as well.
- Added: `change` answers `added`, the id in full of the thing it added or put back. The page selects it.
- Fixed: the names in Find's list were white on white.
- Fixed: in a window under about 1,300 points wide the bar ran off the side. It now takes a second row, and a
  long title is cut short.
- Fixed: Escape closes the list of changes and the differences as it closed the guide, the one on top first.
- Fixed: a button that cannot be pressed looks so everywhere, not only in the bar.
- Changed: the page sets the names in the bench's sentences as code, where it showed the backticks.
- Added: the list of changes marks each change of yours to a shared variant that is not shared yet; a line at
  the foot of the window says when a variant was shared or adopted; a topic the guide names is a link to it.
- Fixed in the guide: the list shows models first; where **Make a text of this** and **Add…** are; where the
  page says what a change broke.

## 0.12.0 (2026-12-12)

B8, out: something to hand to a colleague. The last step of this phase.

- Changed, breaking: `view`'s `shut`, not said, lets the view choose. A picture of more than 150 links or 400
  things is then drawn folded, every container shut, or answered as tables where there is nothing to fold. Said,
  `shut` is done whatever the size, and `[]` draws everything open.
- Added: a picture says which containers are `shut`, and a picture or tables say in `over` what was done for size.
  `views` reports the limits as `budget`. The page shows the line, with **Draw all of it**.
- Added: Northvale, the large example, in `examples/northvale/`, brought across from the Explorer and adapted to
  PHASe 0.12.
- Added: packaging. `tools/package.sh` makes an application and disk image on macOS, an installer on Windows, a
  `.deb` and an `.rpm` on Linux; a workflow run by hand on GitHub does all three. Nothing is signed.
- Changed: `serve` gives a browser the page compiled into the program, so an installed program needs no checkout.
  `GULLIVER_BENCH_WEB` still names a folder to serve another from.
- Added: `serve --port 0` takes any port that is free, and says which.
- Added: the guide topic `installing`. The guide is read through and says what the program does now.
- Changed: `render` of a view that is listed for its size says so, and how to draw all of it.
- Changed: the program's icon is drawn from `icons/icon.svg`, in every size a package needs.

## 0.11.0 (2026-12-12)

B7, the agent: Claude Code, or any other agent, working on a variant beside the person.

- Changed, breaking: `gulliver-bench mcp` no longer offers `open`, `survey`, `new-project` and `reveal`, which
  reach beyond the open project, and refuses a call to one. `commands` says each command's `reach`.
- Added: on connecting, an agent is told whom it acts for, its limits, the skills, the library and the names of
  the schemas' classes.
- Added: `write-file` writes one file inside a variant of the person's own changes, and answers with the
  variant's check. A path anywhere else is refused, by whatever way in it is asked.
- Added: `read-file` reads any file of the project or its library as text, but not another person's unshared
  changes.
- Added: `query` asks a schema or a model a SPARQL SELECT or ASK, in any version.
- Added: `digest` says a schema whole in Markdown: every class and property with what it is for.
- Added: `check` says what is wrong in a version: in its schemas and models, in its texts' links, and which files
  Gulliver passed over.
- Added: `skill` lists the skills an agent works by and gives one; a project may add its own in `skills/`.
- Added: the kind of refusal `not-allowed`, HTTP status 403 from `serve`.
- Added: the guide topic `working-with-an-agent`.

## 0.10.0 (2026-12-12)

B6, text: the model told as a story, and documents that point at it.

- Changed, breaking: the `text` and `changes` views answer with `sections`, each a `title` and its `things`, and
  `by` (`bands` or `packages`), in place of `packages` with a `name`. A model in a project with a legend is told
  band by band in the map's order, then `Not on the map`; a schema, and a model with no legend, by package. Each
  link has `words`, the sentence it is read as, from the legend's `links:` or the link's own name.
- Added: any command answered in parts. `gulliver-bench call --parts` prints a part a line; `serve` answers
  `POST /parts/<command>` as lines of JSON. A view that is words gives `begin`, a `section` at a time, then `end`;
  anything else one part, `whole`. The page draws a text as it arrives.
- Added: `render <target> text` writes the story as Markdown. A grid or tables are still refused.
- Added: texts. `texts`, `read-text`, `new-text` and `write-text`: Markdown files in `texts` folders (common's,
  a shared variant's, a person's) whose links `[name](@id#thing)` and pictures `![caption](view:name)` point at
  the model. The project file may say `texts:`; it is `texts` unless said.
- Added: links are checked. A link to something not in the version is reported with its file and line by
  `read-text`, counted by `texts`, and listed by `changes` in `texts`.
- Added: `thing` answers with `mentioned`, the texts that mention the thing, and `link`, how a text links to it.
- Changed: `share` carries a person's texts into the shared variant, and `adopt` makes a variant's texts common's.
- Changed: `stamp` covers the texts of the version as well as the library's files.
- Added: in the page, the Texts list and **Make a text of this**, a document with **Write**, **Link to this** and
  **Save**, **Mentioned in** in the properties pane, and links that point at nothing in the Changes sheet.
- Added: the guide topic `texts`.

## 0.9.0 (2026-12-12)

B5, adopt: common moved on by a variant, under common's tests and a proof.

- Added: `adopt` folds a shared variant into common's own files and takes the variant out of `variants/`. It takes
  the `variant` and `write`: without `write: yes` it writes nothing and says what adopting would do. Common's
  tests are run on the variant first, and any that does not hold stops it. The variant is compacted in memory, each
  part is carried out on common's file for that package or becomes a file, and the result is proved to say what
  the variant said, before anything is written and again after; if the second proof fails every file is put back.
  The answer's `outcome` is `ready`, `adopted`, `tests-unmet`, `not-the-same` or `not-read`.
- Added: a variant may carry test files of its own, in a `tests/` folder, which are read in place of common's of
  the same name when it is adopted. `adopt` shows each test as `added`, `changed` or `removed` by the variant, and
  the variant's file becomes common's.
- Changed: `share` carries the test files in `changes/<person>/<variant>/tests/` into the shared variant.
- Added: `changes` says in `adopt` whether the variant can be adopted. The Changes sheet has **Adopt into common**.
- Changed: Corner Clinic's `gulliver.yaml` reads `schemas/*.schema.yaml`, where an adopted change to the schema
  lands. A project whose schema lies outside its folder needs such an entry before a variant that changes the
  schema can be adopted; without it `adopt` answers `not-read` and keeps nothing.
- Added: the guide topic `adopting`.

## 0.8.0 (2026-12-11)

B4, compact: a long variant made short, and proved to say the same.

- Added: `compact` replaces a variant's change files with the fewest that say the same, one for each schema or
  model and package. It takes the `variant` and `of`: `mine` (your own changes to it) or `shared` (the variant as
  everyone reads it). The new files are proved against the old before anything is replaced: Gulliver reads the
  library both ways and every statement is compared. If they differ, nothing is replaced and `differs` lists
  what only one reading says. The Changes sheet has a button for it.
- Added: `changes` says in `undo` which file `undo` would take back, and in `compact` which of `mine` and `shared`
  there is something to compact in.
- Changed: `undo` refuses to take back a compacted file, which is many changes.
- Changed: things and links are given in an order of their own (things by id, links by their ends and name), not
  the order of the files, so the same model reads and draws the same however its files are split. A picture may
  be laid out differently than 0.7.0 laid it out.
- Added: the guide topic `compacting`.

## 0.7.0 (2026-12-11)

The last three places that did not say what became of a thing, or what kind of refusal it was.

- Changed: a cell of the matrix is `{says, change, was}`, where it was a bare text. `change` says what became of
  it, set beside the same cell of the other version; `was` is what it said there, when the comparison is in
  full. In full, rows and columns only the other version has are listed in. `marking` is `signs` or `full` as in
  every other view; `listed`, which only the matrix said, is gone.
- Added: `thing` takes `against`, and says in `versions` which version it read, which it is set beside, and what
  became of the thing with each way it differs, as `compare` lists it. The properties pane shows it.
- Changed: `call` writes a refusal on standard error as JSON, `{"kind": "...", "error": "..."}`, where it wrote
  the sentence alone. `mcp` gives the same as the tool result's structured content, with the sentence as its text.

## 0.6.0 (2026-12-11)

One word for what became of a thing, and one place that works it out.

- Changed: every answer of `view` says which versions it is of, in `versions`: the `variant` it shows and what it
  is set `against`, with how much of the difference it shows (`marking`: `signs` or `full`) and the `changes`
  themselves, the same list `compare` gives for the target. A picture and the matrix say it too, so what a picture
  marks can be read as data. The matrix marks nothing in its cells, and says so: its `marking` is `listed`
  (until 0.7.0). `against` at the top of the text and the tables, a bare name, is gone.
- Changed: a variant looked at with no comparison asked for is set beside common for its signs, and the bench draws
  them: the heavier edge on what the variant added or changed is in the SVG, and so in `render`, where before the
  page painted it on.
- Added: a call that is refused says what kind of failure it is beside its sentence: `serve` and the window send
  `{"kind": "...", "error": "..."}`. With no project open the kind is `no-project`, an error of its own.
- Added: `variants` says of each version whether it has changes to list (`lists_changes`) and what it can be
  compared with (`compare_with`); `change` says what it removed, in `removed`.
- Changed: `tools/check.sh` holds only the bench's own crates to rustfmt, not Gulliver beside it.
- Changed: the text, the tables, a picture, the library's signs and the `compare` list are all marked from one
  comparison, so they cannot disagree. A class whose property now may hold several, or no longer may, is a class that
  changed, everywhere: `compare` says so too, where before only the table did.
- Added: a table of one class of a schema says what became of the class, in `change`.
- Changed: `contents` says what the variant did to a thing in `change` (it was `mark`), with the same words as
  everywhere else: `added`, `changed`, `removed`.

## 0.5.3 (2026-12-11)

- Added: `offers`, for a selected element, lists with each link the elements it can be made to, in `to`: the
  model's elements of the class the link holds, or of a kind of that class, less those the element is linked to
  that way already.
- Changed, in the page: the *Link it* form's *To* lists only those, once the link is chosen.

## 0.5.2 (2026-12-11)

- Added: `view` with `against` marks the text and the table as it does a picture. A thing or a row says `change`:
  `added`, `changed` or `removed`. What was removed is listed in. A changed thing's lines and links say which are new
  and which are gone; a changed row gives its cells as they were, in `was`. A thing or a row that was renamed gives the name it had, in
  `was_name`. The answer says what it was compared with, in `against`.
- Added: the view `changes`, of a schema and of a model: the text of only what differs, compared with common unless
  `against` names another version.
- Added, in the page: the start page lists the projects that were open lately.

## 0.5.1 (2026-12-11)

- Fixed: `change` refuses a change that changes nothing where it used to write a file for it: a `link` that is
  already there, an `unlink` of a link that is not, and a `set-property` to what the element already says.
- Tests: `tests/seeing.rs` sets every property and makes every link each element of Corner Clinic is offered, and
  checks that the thing, the text, the table, the picture, the marks, the list of changes and the comparison all say
  so; that a change shows in every view there is; and the same for what is added, removed and changed in a schema.
- Tests: the copies of Corner Clinic the tests work on leave out `changes/` and `variants/`, which hold whatever a
  person did while trying the bench on the example.

## 0.5.0 (2026-12-11)

B3, sharing and comparing.

- Added: the command `share`. It moves a person's changes to a variant into `variants/<name>/`, where everyone on the
  project reads them. What it would overrule that someone else put there is listed first, and nothing is written
  over it unless the call says `overrule: write`.
- Added: the command `compare`: what was added, removed and changed between any two of common and the variants, with
  what changed in each thing, and what the check finds wrong in one and not in the other.
- Added: `view` takes `against`, and draws a picture with what was added, changed and removed marked on it. The
  picture's key then says what the three colours mean.
- Added, in the page: Share in the Changes sheet, with what would be overruled; *Compare with…* and *Differences* in
  the bar.
- Added: the guide's topics `sharing` and `comparing`.
- Changed: the bench now writes in `variants/` as well as `changes/<person>/`, when a variant is shared.

## 0.4.0 (2026-12-10)

B2a, using it: what the owner asked for after working with B2.

- Added: the views `text` and `table`, of a schema and of a model. A target now opens as text.
- Added: the commands `find`, `survey`, `new-project`, `open` and `reveal`. The program starts with no project open
  when none is named, and `survey`, `new-project`, `open` and `commands` answer then.
- Added: `contents` marks each thing a variant added or changed; a failure of the check lists the things its words
  name; `project` gives the project file in full.
- Added, in the page: a start page that opens a project or makes one of a folder; Find; back and forward; marks in the
  list, the picture, the text and the table; a check line that goes to its thing; Save picture; Show file; panes that
  can be made wider. The page keeps what is folded, the widths, the variant, the target and the view.
- Changed, and breaking: `view` with no `view` named answers the text, not a picture (`kind` is `words`). `render`
  with no view named still draws a picture.
- Changed, and breaking: in what `views` answers, a view's `grid: true|false` is now `form`: `picture`, `grid`, `words`
  or `tables`.
- Changed: the library lists models before schemas.
- Changed: `new-project` writes `bench.yaml`, and `gulliver.yaml` where a folder has none. It is the one time the bench
  writes outside `changes/` and `variants/`, and it changes no file that is there.

## 0.3.0 (2026-12-10)

B2, changing.

- Added: variants, read as common's library with a variant's files after it; the commands `variants`, `new-variant`,
  `change`, `changes`, `undo` and `offers`; thirteen change operations on a model and a schema; the check after every
  change; the variant selector, Edit and Changes in the page; three guide topics.
- Added: `library`, `contents`, `view`, `thing` and `stamp` take `variant`.
- Changed, and breaking: commands are named in kebab-case. No command that existed before is renamed by it.
- Changed: `thing` says where a thing is said as common, a shared variant or mine, and no longer shows a value a later
  file took away.
- Changed: Corner Clinic's `con-lease` is a Condition, for PHASe 0.9.

## 0.2.1 (2026-12-09)

The repair of the code, in seven steps. Nothing a person sees was meant to change.

- Changed: the command line is read by `clap`, and a call's arguments by typed structs. The wording of some refusals
  changed, and a mistyped form no longer opens the window.
- Changed: everything public is documented, and the check holds the code to that.

## 0.2.0 (2026-12-06)

B1, looking.

- Added: the commands `views`, `view` and `thing`; `gulliver-bench render`; eleven views of a schema or a model, grouped
  by package; the map and its legend; selecting and the properties pane.

## 0.1.0 (2026-12-06)

B0, the frame.

- Added: one program with five ways in (the window, `call`, `render`, `mcp`, `serve`); the project file; the library by
  package; the guide; the commands `project`, `library`, `contents`, `stamp`, `guide` and `commands`.
