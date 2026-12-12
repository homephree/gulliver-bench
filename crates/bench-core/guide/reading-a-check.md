---
title: Reading a check
about: What Gulliver's check says after a change, where it is shown, and what to do about it.
---

# Reading a check

After every change the bench asks Gulliver to check what the change touches: the model or schema that was changed,
and, for a schema, every model written with it.

## Where it is shown

- When you make a change, a line at the foot of the window says what was changed and what the change **broke**: what
  the check finds wrong now that it did not find before. It stays until you close it or make another change.
- **Changes** lists the variant's changes, and shows beside each one what it broke that is still wrong.
- Under the list is everything the check finds wrong in what the variant changes, whichever change it came from.

Where a failure's words name a thing, its name is shown beside them as a link: choose it and the bench goes to that
thing. Gulliver's check gives words and no place, so the bench finds the thing by its id in the words, and a failure
that names none has no link.

A failure does not stop the work. You may go on, and mend it with another change or by undoing the one that caused it.

From the command line, and to an agent, `check` says the same of a whole version: every schema and model, the
links in its texts, and its saved views (see *Saved views*).

## What a failure looks like

The words are Gulliver's own. The commonest:

- *has undeclared type*: an element's class is not in the schemas the model is written with.
- *which this model's view does not declare*: a link points at something that is not there, often because it was
  removed.
- *expected one of*: a link points at a thing of the wrong class.
- a required property has no value.

## A change that cannot be read

One kind of change is refused outright: one that Gulliver cannot read at all, such as taking away a link that is not
there. The bench removes the file it wrote and says what Gulliver said.

## Common's tests

Common's own tests, in `tests/`, are another thing: questions with the answers the agreed model must give. They
are run when a variant is adopted into common, and every one must hold: see *Adopting a variant*.
