# Changes to Gulliver Bench

The bench is versioned by [Semantic Versioning](https://semver.org). What counts as its public face, and when each
number moves, is in CLAUDE.md under "Versions". Newest first.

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
