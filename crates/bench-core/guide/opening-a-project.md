---
title: Opening a project
about: The project file, what it says, the ways to open one, and making a new one.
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

## A library that names a repository

A library file may read from another repository at a stated version, such as
`sources: {phase: {github: homephree/phase, version: v0.13.0}}`. Gulliver's own program copies it to this computer:
run `gulliver fetch` once in the project's folder before opening the project. The bench does not fetch. If it has
not been done, opening the project says so, in Gulliver's words: *has not been fetched: run `gulliver fetch`*.

The bench names a file of such a repository by its source and version, as
`phase@v0.13.0:schemas/core/element.schema.yaml`. It is read and never written.

## Ways to open one

- **In the window**: *Open a project* and choose a `bench.yaml`. The bench remembers it and opens it next time.
- **In a browser**, under `gulliver-bench serve`: give the path of the project file or its folder.
- **From the command line**: `gulliver-bench path/to/bench.yaml`. A folder that holds a `bench.yaml` works too.
- With nothing named, the bench opens the project the current folder is in, then the one it had open last.
- **Open…**, at the top of the window, lists the projects that were **open lately** on this computer, the last one
  first. Click one to open it; **×** takes it off the list and does not touch the project.

## Making a new project

On the opening page, or from **Open…** in the bar, choose **New project**.

- **From a folder you have.** Give the folder. The bench looks through it and lists the schemas and models it finds,
  folder by folder, as the entries of a library; untick what does not belong. If the models are written against a
  schema that is not in the folder, the bench says which, and you add where it is kept: a path from the folder, such as
  `../phase/schemas/core/*.schema.yaml`.
- **New.** Give a folder that is not there yet and the bench makes it. Add the places its schemas and models will be
  read from.

Then **Make the project**. The bench writes `bench.yaml`, and `gulliver.yaml` with the library you chose, and opens
the project. A folder that already has a `gulliver.yaml` keeps it as it stands. Nothing that is there is changed, and
if the project cannot be opened the two files are taken away again.

From the command line the same three steps are `survey`, `new-project` and `open`. They need no project to be open:

```
gulliver-bench call survey '{"folder": "/home/me/clinic"}'
gulliver-bench call new-project '{"folder": "/home/me/clinic", "library": ["models/*.model.yaml"]}'
gulliver-bench call open '{"project": "/home/me/clinic"}'
```

The folder is written as your system writes it: `/home/me/clinic` on Linux, `/Users/me/clinic` on a Mac. On
Windows it is `C:/Users/me/clinic`, with `/` between its parts, since `\` means something else inside the quotes;
and a Windows command prompt wants the argument in double quotes with each `"` inside written `\"`.

## Who you are

Your changes will be kept in a folder under your name, so the bench needs one. It takes the name you are signed in
to this computer with. `--as NAME` on the command line gives another. A name is letters, digits, `-`, `_` and `.`.

If the project file cannot be read, the bench says which line is wrong and what a project file may say.
