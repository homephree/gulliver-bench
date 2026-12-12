---
title: Finding your way
about: Find anything by name, go back to where you were, see what you changed, and what the page remembers.
---

# Finding your way

## Find

The **Find** box in the bar looks through the whole library: every schema and every model. Type part of a name or of an
id and the bench lists what it found, the names that begin with what you typed first. Choose one and the bench opens
the schema or model it is in and selects it. Capitals do not matter. `/` puts the cursor in the box.

## Back and forward

Following links takes you from thing to thing, and from one model to another. **◀** and **▶** in the bar go back to
what you were looking at and forward again, like a browser. So do `⌘[` and `⌘]` (`Alt ←` and `Alt →` elsewhere).

**Escape** closes what is open over the page: the guide, the list of changes, the differences. With the guide open
over one of the others, it closes the guide first.

## What you changed

In a variant, the list on the left marks what the variant did: **+** beside a thing it added, **•** beside a thing it
changed. The picture draws the same things with a heavier edge, in the colour of what became of them, and the text
and the table put the same sign beside their names. Common has no marks. What a variant removed is not listed here; **Changes** says so, and with Edit on the properties pane
offers to put it back.

A mark says that a thing is not as common has it. What exactly is different, what was removed, and any two
versions side by side are in **Comparing**.

## What the page remembers

The page keeps how you left it, for each project and each person, on this computer:

- which schemas, models and packages are folded shut in the list on the left;
- how wide the list and the properties pane are: drag the edge between two panes to change it;
- the variant and the schema or model you were looking at;
- the view you chose. Choosing another schema or model keeps your view where it has that view, and otherwise shows
  the text; your choice comes back when you return to something that has it.

None of this is in the project's folder. It is not a change, and nobody else gets it.

## Files changed outside the bench

The bench looks at the library's files every few seconds. When an editor, or an agent working beside you, changes a
file, adds one or takes one away, the bench reads the library again and shows what the files now say. Nothing needs
reloading.

## Out of the bench

- **Save picture** under a picture writes it as an SVG file where you choose.
- In the properties pane each property says which file states it. **Show file** beside it shows that file in the
  computer's file manager.

## From the command line

```
gulliver-bench call find '{"text": "surgery"}'
gulliver-bench call reveal '{"file": "models/operations.model.yaml"}'
```
