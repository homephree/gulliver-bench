---
title: Making a view
about: How to turn a request in words ("a view of every service nobody staffs") into a saved view the person finds in the window. Read when asked for a view, a picture or a list of only some things.
---

# Making a view from a request

The person asks in words for a view of some of the things. You find the selection that says it, try it, and
keep it with `save-view`. It then appears under **Views** in their window within a few seconds, and they can
open it, change it and keep it again.

**You make a selection, and the selection makes the view.** Nothing asks you again when the view is drawn, so
the view must be right as it is kept, and must say where it came from.

## 1. Find what it is a view of

`library` lists the schemas and models. A view is of one of them. Ask if the request could mean two.
`variants` lists the versions: keep the view in the variant the person is working in. Kept of `common` it goes
into their variant `draft`, and the answer says so.

## 2. Say which things

A selection is said one of three ways. Use the first that can say what was asked.

- **A form**, when the request is about what things are: classes, packages, a text they hold, a link they
  have or lack, or what is near one thing. `selectable` lists the names a form may use: use them exactly.
  `{"form": {"classes": ["Service"], "lacks": [{"link": "ownedBy", "end": "leaves"}]}}`. A person can read
  and change a form in the window's boxes, so prefer it.
- **A viewpoint**, when `selectable` lists one that is what was asked: `{"viewpoint": "phase-operations"}`.
- **A query**, for anything else: a SPARQL SELECT whose `?e` is the things to keep. Read the skill
  `querying` first, and `digest` for the class and property names.

## 3. Try it before keeping it

Ask `view` with the selection, in the `table` view: its `selected` says how many things were kept, of how
many, with any warning, and its rows are the things.

- **A warning** means a name nothing answers to: a misspelling or a wrong prefix. Mend the selection.
- **Nothing kept** is a selection to look at again, unless the request can truly be empty ("services nobody
  owns" may be none). If it is truly empty, say so to the person and ask whether to keep the view anyway.
- **Read the rows.** Are these the things the person meant? A query that keeps too much is as wrong as one
  that keeps nothing.

For a query, the view `rows` shows its whole answer, a column for each variable.

## 4. Choose how it is shown

`views` lists the views of the target and what each can be set to. Words and tables suit a list; a picture
suits how things are linked. In a picture, `"around": 1` draws what is one link from the things kept, faded:
use it when the things kept are not linked to each other. Set nothing you have no reason to set.

## 5. Keep it

```
save-view {
  "variant": "evening",
  "title": "Services nobody owns",
  "about": "What the evening clinic would have to find an owner for.",
  "prompt": "a view of every service nobody owns",
  "view": { "target": "model:@corner-clinic", "view": "flow", "around": 1,
            "select": { "form": { "classes": ["Service"], "lacks": [{"link": "ownedBy", "end": "leaves"}] } } }
}
```

- `title` is what the person reads in the list: say what the view is of, in their words.
- `prompt` is **what the person asked, as they said it**. Always give it: it is how the view says where it
  came from.
- `about` is one line on what it is for, when you know.
- `view` is exactly what you gave `view` when you tried it, without `variant`.

The answer says the file, and `selected` again. A view of the same name of the person's own is written over,
and the answer says `replaced`: when you did not mean to replace one, give another `name`.

## 6. Say what you did

Tell the person the view's title, which variant it is in, how many things it keeps, and what the selection
is, in a sentence. If you had to choose between two readings of the request, say which you took.

## Afterwards

`saved-views` lists the views of a version, each with what is wrong with it: a view goes stale when a class
it names is renamed or removed. To mend one, keep it again under the same `name`. `remove-view` takes away
one of the person's own. A text can show a saved view: `![caption](view:saved/<name>)`.
