---
title: Comparing
about: How two versions differ, as a list, on the picture and in the checks.
---

# Comparing

Any two of common and the variants can be compared. Both are read by Gulliver as it reads anything, and the two
readings are set side by side. Nothing is worked out from the change files.

## On screen

Tick **Compare**, at the top of the window. The version on screen is then compared with common, or, looking at
common, with the first variant; the box beside the tick names it, and chooses another. Every picture, the text and
the table show what the version on screen did, compared with that one:

| | |
|---|---|
| green | **added**: only the version on screen has it |
| amber | **changed**: both have it, and it does not say the same or link to the same |
| red | **removed**: only the other version has it. It is drawn in, so you can see where it was |

Links are marked the same way. The key beside the picture says what the colours mean.

In the **text**, a thing says *added*, *changed* or *removed* beside its name. One that changed shows the lines that
are new in green and, struck through in red, the lines that are gone. In the **table**, a row says the same, and a
cell that changed shows what it was, struck through, before what it is. In the **matrix**, a cell that differs is
coloured the same way and shows what it said before; a cell stands for links between two classes, so it changes
when any of them does.

The **properties pane** says what became of the thing that is selected, under its name, with what changed in it.

## Only what changed

The view **Changes** is the text with everything that is the same left out: what the variant on screen did, and
nothing else. It compares with common unless **Compare** is ticked and names another version.

Untick **Compare** to stop. Its controls are put away with it.

## As a list

**Differences**, which is there while **Compare** is ticked, opens the whole comparison:

- under each schema and model, every class and element added, changed and removed. One that changed says what
  changed in it: a property, a link, its name, an element's class, a class's description, each with what it was and
  what it is. Click a name to go to it. One that was removed is shown in the version it is still in.
- **The check**: what Gulliver's check finds wrong in one version and not in the other. What is wrong only in the
  version on screen is what it broke; what is wrong only in the other is what it put right.

## What you compare is what you read

A variant you have changes of your own in is compared as you read it: with your changes. Somebody else comparing
the same two sees it without them until you share.

## From the command line

```
gulliver-bench call compare '{"to": "longer-hours"}'
gulliver-bench call compare '{"from": "longer-hours", "to": "evening", "target": "model:@corner-clinic"}'
gulliver-bench call view '{"target": "model:@corner-clinic", "variant": "longer-hours", "view": "changes"}'
gulliver-bench render model:@corner-clinic flow '{"variant": "longer-hours", "against": "common"}' --out compared.svg
```

`from` is common if not said. What `to` has that `from` has not is added.

Every answer of `view` says which versions it is of, in `versions`: the `variant` it shows, and `against`, the
version it is set beside, with the same list of `changes` that `compare` gives for the target. Its `marking` says
how much of that the view itself shows: `full`, with what was removed drawn or listed in and what a changed thing
was; `signs`, only that a thing was added or changed, which is how a variant looks when nothing is asked. Each thing
in a text or a table, and each cell of the matrix, says what became of it in `change`: `added`, `changed` or
`removed`. So anything that calls the bench can know what a picture marks without reading the picture.

`thing` takes `against` too, and says in `versions` what became of the one thing it describes:

```
gulliver-bench call thing '{"target": "model:@corner-clinic", "variant": "longer-hours", "id": "svc-day-surgery"}'
```
