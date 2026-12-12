---
title: What this is
about: What the program is for, what it does, and what to do first.
---

# What this is

Gulliver Bench is a program for working on **models** and the **schemas** they are written in. A schema says what
kinds of thing there are and how they may be linked. A model is the things themselves: this service, that need, the
risk between them.

Everything is kept as plain files in a **project**, which is a folder with a project file in it. Nothing is hidden in
the program. Gulliver reads the files; the bench shows what Gulliver finds.

What everyone on a project works from is called **common**. The bench never edits common. Changes are made in
**variants**, which are folders of files of their own.

## What it does

- **Opens a project** and lists its library: every schema and model, the files that make each up, and its things
  by package. A folder of models that is not a project yet is made into one.
- **Shows a schema or a model** as text, as a table and as pictures, and says what a selected thing is: its
  properties, which file says each, and its links, each a click away. A model too large to read as one picture is
  drawn folded.
- **Keeps every change in a variant**: a named set of changes on top of common, in a folder of your own. You
  **share** a variant with the project when it is ready, **compact** it when it has grown long, and **adopt** it
  into common, under common's tests.
- **Compares** any two versions: on the picture, in the text and the table, and as a list.
- **Reads as text**: a model told as a story in the order of its map, and documents of your own that point at
  the model and are checked with it.
- **Works with an agent**, such as Claude Code, which reads everything and writes only in your own changes.

Everything the window does is a command, and the same commands answer from the command line, to an agent and to a
browser: see *The command line*.

## First

1. Open a project: see *Opening a project*.
2. On the left, choose a model. It opens as text; the bar above offers the pictures: see *Views*.
3. Click a name or a box and read the pane on the right: see *Selecting and the properties pane*.
4. Turn **Edit** on and change something. The change goes into a variant of your own: see *Variants and your
   changes*.
5. Read *Where files go* to see what the project holds.
