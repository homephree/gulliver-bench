---
title: Opening a project
about: The project file, what it says, and the ways to open one.
---

# Opening a project

A project is a folder with a **project file** in it, called `bench.yaml`. The file is small. It says what the project is
and where its parts are. Paths in it are relative to the file.

```
title: Corner Clinic
about: One paragraph saying what this project is.
library: gulliver.yaml     # Gulliver's library file: what common is
variants: variants         # shared variants, one folder each
changes: changes           # each person's own changes, under their name
tests: tests               # common's regression tests
```

Only `library` matters to begin with, and it may be left out: without it the bench looks for `gulliver.yaml` beside the
project file. The library file must be called `gulliver.yaml`, because that is how Gulliver finds a library.

## Ways to open one

- **In the window**: *Open a project* and choose a `bench.yaml`. The bench remembers it and opens it next time.
- **From the command line**: `gulliver-bench path/to/bench.yaml`. A folder that holds a `bench.yaml` works too.
- With nothing named, the bench opens the project the current folder is in, then the one it had open last.

## Who you are

Your changes will be kept in a folder under your name, so the bench needs one. It takes the name you are signed in
to this computer with. `--as NAME` on the command line gives another. A name is letters, digits, `-`, `_` and `.`.

If the project file cannot be read, the bench says which line is wrong and what a project file may say.
