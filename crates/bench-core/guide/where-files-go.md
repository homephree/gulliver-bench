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
| `models/`, `schemas/` | Common's own files. One file for each package, where that can be done. | you |
| `legend.yaml` | The bands of the map: which class sits in which. Optional; see *The map*. | you |
| `tests/` | Common's regression tests. | you |
| `variants/` | Shared variants, one folder each. | the bench, when a variant is shared |
| `changes/<your name>/` | Your own changes, one folder for each variant you are working on. | the bench, when you change something |
| `guide/` | The project's own topics for this guide, one Markdown file each. Optional. | you |

The project's first page shows the same list for the project that is open, and says which are there.

## What the bench writes

The bench writes in two places only: your own folder under `changes/`, and `variants/`. At this step of the build it
writes only the first: each change you make is a file there. It never edits common's files as you work.

Outside the project the window keeps one thing: which project was open last, in this computer's settings folder for the
program.

The bench runs no version control. If the project is kept in a repository, that is done outside the bench.
