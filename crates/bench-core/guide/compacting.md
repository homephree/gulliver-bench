---
title: Compacting a variant
about: Replacing a long run of changes with the fewest files that say the same, and the proof that they do.
---

# Compacting a variant

Every change you make is one small file. A variant that has been worked on for a week is a few hundred of them,
and most no longer matter: the description you set five times, the service you added and then took away.

**Compacting** replaces a variant's change files with the fewest that say the same thing: one for each schema or
model the variant changes, and each package of it.

- What was added and then removed is gone.
- A property set several times is left with its last value.
- A thing removed and then put back is as it was, and nothing is written for it.
- What the variant says it is for, and any other file in its folder, is left as it is.

The variant reads exactly as it did. Only the files are fewer.

## It is proved before it is written

The new files are written beside the old ones first, in a folder nothing reads. Gulliver then reads the variant
twice, once from the old files and once from the new, and every statement of every schema and model on the library
is compared.

If the two readings are the same, the old files are removed and the new put in their place.

If they differ in anything, **nothing is replaced**. The answer lists each statement that only one reading makes:
the schema or model, which reading says it (`before` or `after`), and the statement itself. That happens when a
file written by hand says something the bench does not write, such as a link with an id of its own. The variant is
not harmed by it, and goes on working as a long one.

## How

Open **Changes** while the variant is on screen. The sheet has a button for each thing there is to compact:

- **Compact your changes**: your own changes to the variant, which nobody else reads yet.
- **Compact the shared changes**: the variant as everyone reads it. Anyone on the project may do this. Changes of
  your own that lie on top of it stay as they are, and the proof is made with them too.

A button is there only while there is something to gain: more than one change file, and among them one that
compacting has not written already.

## Afterwards

A compacted file is named for what it holds, `0001-compact-<model>-<package>.model.yaml`, and its first line says
who made the changes in it and when it was compacted. **Changes** lists it as one entry.

- The next change you make is the next numbered file, as ever.
- **Undo** takes back a change made since compacting. It does not take back a compacted file, which is many
  changes. Compact when you are sure of what is there.
- Sharing, comparing and every view work as before: a compacted variant is a variant.

Adopting a variant into common compacts it first, in memory: see *Adopting a variant*.

## From the command line

```
gulliver-bench call compact '{"variant": "longer-hours"}'
gulliver-bench call compact '{"variant": "longer-hours", "of": "shared"}'
gulliver-bench call changes '{"variant": "longer-hours"}'
```

`compact` answers whether the files were `written`, the files `replaced`, the `files` that replaced them, and what
`differs` (nothing, when it was written). `changes` says in `compact` which of `mine` and `shared` there is
something to compact in, and in `undo` the file that `undo` would take back.
