---
title: Adopting a variant
about: Folding a shared variant into common, under common's tests, and what happens to the variant afterwards.
---

# Adopting a variant

**Adopt** folds a shared variant into common. It is how common moves on, and it is the only time the bench writes
common's own files.

Afterwards common says exactly what the variant said, and the variant is gone from `variants/`: what it said is
common now.

## Common's tests decide

Common carries its regression tests in `tests/`: questions with the answers the agreed model must give. Before
anything is written, the bench runs them **on the variant**. Every test must hold. One that does not stops the
adoption, and the answer says which test, in which file, and what was found.

A variant that means to change an answer changes the test that holds it. A test is a file, so the variant carries
its own:

1. Copy the test file from `tests/` into a `tests/` folder in your own changes to the variant:
   `changes/<your name>/<variant>/tests/corner-clinic.test.yaml`.
2. Change the answer there, add a test, or take one out.
3. Share the variant. The test file goes with it, to `variants/<variant>/tests/`.

The variant's file is then read in place of common's of the same name. Adopting shows each test with what the
variant did to it (**added**, **changed**, **removed**), so a changed answer is seen and agreed to, not slipped in.
When the variant is adopted, its test file becomes common's.

A test file is for the schema or model its `id:` names, or its file's name where it gives none.

## What is written

The variant is compacted first, in memory, to one part for each schema or model and package (see *Compacting a
variant*). Then:

- **A model's part is carried out on common's own file for that package.** An element the variant removed is
  removed from the file that declares it; a value it changed is changed where the element lies; a new element is
  added to the file that holds the most of its package, or to a new file `<model>-<package>.model.yaml`. Common's
  files take nothing away from themselves afterwards: they simply say the new thing. Only the files that change
  are written, and they are written afresh: the comments at the head of a file are kept, comments further in and
  the layout are not.
- **A schema's part joins common as a file**: `<schema>-<package>.schema.yaml`, beside common's other files of the
  schema or in the project's `schemas/` folder. Where common has such a file already, the part is folded into it.
- **A test file** the variant changed takes the place of common's.
- **A text** of the variant becomes common's, in the project's `texts/` folder.
- **A saved view** of the variant becomes common's, in the project's `views/` folder.

No file outside the project folder is ever written. A schema read from somewhere else (PHASe, in a checkout beside
the project or fetched from its repository) gains a file in the project's `schemas/` folder, so the library file must have an entry that reads
it, such as `schemas/*.schema.yaml`.

## It is proved

Common's files as they would be are first written into a folder nothing reads. Gulliver reads the library from
them, and every statement of every schema and model is compared with what the variant says. If anything differs,
nothing is written, and the answer lists what differs.

Then the files are written, and the proof is made once more on the library as it now is. If it fails there, which
happens when the library does not read a new file, **every file is put back as it was**, and the answer names the
files the library did not read.

## Ids that clash

Two variants can each give a new element the same id, and neither says anything wrong on its own. Once one of them
is adopted, common has an element of that id, and the other variant's element **is** that element: its name and
its links are added to common's, and two things have become one without anyone deciding so.

So adopting looks first. For each id the variant gives a new element, it reads the other variants **you can
read** (the shared ones, and your own) and lists those that give a new element that id too. If there are any,
nothing is written.

- If they are two things, rename one: select it, **Its id**, and take the id the bench proposes (see *Editing*).
  Then look again.
- If they are the same thing, added twice, adopt all the same: **They are the same things: adopt**.

A variant of someone else's that they have not shared is not read, so it cannot be listed. Its owner is told when
they next add or rename an element of an id another variant has.

## How

Open **Changes** while a shared variant is on screen. Under **Adopt into common**:

1. **What would adopting do?** runs the tests, works out the files and makes the proof. It writes nothing.
2. If every test holds and the proof is made, **Adopt into common** does it. Where an id clashes, the ids and the
   variants are listed instead, with **They are the same things: adopt**.

## Afterwards

- The variant's folder leaves `variants/`.
- **Changes of your own that you had not shared stay where they are**, in `changes/<your name>/<variant>/`. They
  are now a variant of your own, on the new common, and read as they did.
- Every other variant is now a variant of the new common. One that changed the same things may need mending: a
  variant that takes away something common no longer has is refused by Gulliver until its file is put right.
- If the project folder is in a repository, this is the moment to commit. The bench runs no git commands.

Anyone on the project may adopt.

## From the command line

```
gulliver-bench call adopt '{"variant": "longer-hours"}'
gulliver-bench call adopt '{"variant": "longer-hours", "write": "yes"}'
gulliver-bench call adopt '{"variant": "longer-hours", "write": "yes", "clash": "adopt"}'
```

Without `write`, nothing is written. The answer's `outcome` is one of:

| outcome | what it means |
|---|---|
| `ready` | every test holds and the proof is made; `write: yes` would adopt |
| `adopted` | common's files are written and the variant is gone |
| `tests-unmet` | a test does not hold in the variant; `tests` says which |
| `not-the-same` | common's files as they would be do not say what the variant says; `differs` lists it |
| `ids-clash` | the variant gives a new element an id another variant gives one too; `clashes` lists them, and `clash: adopt` adopts all the same |
| `not-read` | the library does not read a new file, named in `unread`; everything was put back |

`tests` lists each test with its `outcome` and the variant's `change` to it; `files` lists common's files with
`how` each is written: `merged`, `new` or `replaced`.
