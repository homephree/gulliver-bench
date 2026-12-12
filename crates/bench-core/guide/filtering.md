---
title: Filtering
about: Showing only some of the things of a schema or a model, chosen by what they are, by a query, or by a viewpoint, in any view.
---

# Filtering

A view is of everything in a schema or a model, unless you say which things to keep. Tick **Filter**, in the bar
above the view, and a row opens under it. Whatever you choose there, every view shows only that: the text, the
table, each picture, the matrix. Links are shown between the things that are kept.

The row says how much was kept, as **7 of 25 things**. Untick **Filter** and the view is of everything again.

There are three ways to say which things.

## Boxes

Each box narrows what is kept, and a thing is kept when everything you have said holds of it.

| box | keeps |
|---|---|
| **Class** | things of that class, and of every kind of it. Choose several to keep things of any of them |
| **Package** | things in that package. An element is in the package of its class |
| **Says** | things whose name, or anything they say, holds the text. Capitals make no difference. Press Enter |
| **Link** | things that **have** a link of that name, or that **lack** it: at either end, leaving the thing, or arriving at it. Press **Add** |
| **Near what is selected** | the thing that is selected, and what is within one, two or three links of it |

What you have chosen is listed beside its box, each with a **×** to take it away. **Clear** takes it all away.

So *the services nobody owns* is **Class** Service, and **Link** lacks `ownedBy` leaving it.

## SPARQL

Write a SELECT and press **Run** (or Ctrl+Enter, ⌘+Enter on a Mac). The things it names as `?e` are kept, or those
of its first variable when it has no `?e`:

```
SELECT ?e WHERE {
  ?e a default:Service .
  FILTER NOT EXISTS { ?e default:ownedBy ?owner }
}
```

While the filter is a query there is one more view, **Rows**: what the query answered, a row for each solution and
a column for each variable. Choosing a row selects its thing.

A name that occurs nowhere is nearly always a misspelling or a wrong prefix. The bench says so under the query, in
Gulliver's words, and keeps nothing rather than guess. *Working with an agent* points to how the data is shaped.

## Viewpoint

A viewpoint is a choice of classes, packages and kinds of link that someone has written down and put on the
library, as a `*.viewpoint.yaml` file. Gulliver reads them; the bench lists those that apply to what you are
looking at, each with how many things it keeps. PHASe has one for each of its packages.

## Ask

Say what you want to see in your own words, and the bench has Claude Code find the filter that says it and keep
it as a saved view. See *Asking for a view*.

## What is around them

In a picture, things that are kept are often not linked to each other, and are easier to read in their setting.
Tick **and what is around them**: what is one link away is drawn as well, faded. The text and the table are of
what was kept, and no more.

## Keeping it

**Keep as a view…**, in the filter's row, keeps the filter and the view it is shown in under a title, and lists it
in the library under **Views**. See *Saved views*.

## With a comparison

A filter and **Compare** work together. The filter is applied to both versions, and what is marked is what became
of the things it keeps in either: so a filtered view of a variant shows what the variant did to those things, and
nothing of what it did elsewhere.

## A large model

A picture that is too large to read is drawn folded, and the line above it offers **Filter…** beside **Draw all of
it**. A filter is usually the better answer: the picture is then counted by what it keeps.

## From the command line

`view` takes the same thing as `select`, one of three ways, and `around` for the setting:

```
gulliver-bench call view '{"target": "model:@corner-clinic", "view": "flow", "select": {"form": {"classes": ["Service"], "lacks": [{"link": "ownedBy", "end": "leaves"}]}}, "around": 1}'
gulliver-bench call view '{"target": "model:@corner-clinic", "view": "rows", "select": {"query": "SELECT ?e ?name WHERE { ?e a default:Service ; default:name ?name }"}}'
gulliver-bench call view '{"target": "model:@corner-clinic", "view": "table", "select": {"viewpoint": "phase-operations"}}'
gulliver-bench call selectable '{"target": "model:@corner-clinic"}'
```

A form may say `classes`, `packages`, `says`, `has`, `lacks`, `near` and `steps`. The answer says how much was
kept, as `selected`, with any warning. `selectable` lists what a selection of a target can name: its classes and
packages, the links its things have, and the viewpoints that apply. `render` takes `select` as `view` does.

A filter is not kept when you close the program.
