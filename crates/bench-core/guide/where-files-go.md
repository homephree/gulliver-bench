---
title: Where files go
about: Every folder of a project, what it holds, and who writes it.
---

# Where files go

A project is a folder. This is what is in it.

| path | holds | written by |
|---|---|---|
| `bench.yaml` | The project file: the title, and where the rest is. | you |
| `gulliver.yaml` | Gulliver's library file: which files make up common. | you |
| `gulliver.lock` | Where the library names a repository: the commit its version is. Commit it. | `gulliver fetch` |
| `gulliver.local.yaml` | Your own place for such a repository, in place of the fetched one. Not committed. | you |
| `models/`, `schemas/` | Common's own files. One file for each package, where that can be done. | you, and the bench when a variant is adopted |
| `legend.yaml` | The bands of the map: which class sits in which. Optional; see *The map*. | you |
| `tests/` | Common's regression tests. | you, and the bench when a variant that changes a test is adopted |
| `texts/` | Common's texts: Markdown that points at the model. | you, and the bench when a variant that has texts is adopted |
| `views/` | Common's saved views: each a filtered view kept under a name. See *Saved views*. | you, and the bench when a variant that has saved views is adopted |
| `variants/` | Shared variants, one folder each. | the bench, when a variant is shared or compacted |
| `changes/<your name>/` | Your own changes, one folder for each variant you are working on. | the bench, when you change something or compact |
| `guide/` | The project's own topics for this guide, one Markdown file each. Optional. | you |
| `skills/` | The project's own skills for an agent, one Markdown file each. Optional; see *Working with an agent*. | you |

The project's first page shows the same list for the project that is open, and says which are there.

## What the bench writes

The bench writes in two places only: your own folder under `changes/`, and `variants/`. Each change you make is a
file in the first; **Share** moves your files of a variant into the second. **Compact** replaces the change files of
one or the other with fewer that say the same (see *Compacting a variant*). It never edits common's files as you work.

**Adopt** is the one time it writes common's own files: it folds a shared variant into them, and takes the variant's
folder out of `variants/` (see *Adopting a variant*).

Making a new project is the one other time it writes: `new-project` writes `bench.yaml`, and `gulliver.yaml` where the
folder has none, and only where neither is there yet.

Outside the project the window keeps two things, in this computer's settings for the program: which project was open
last, and how you left the page (what is folded, the widths of the panes, your view). See *Finding your way*.

The bench runs no version control. If the project is kept in a repository, that is done outside the bench.
