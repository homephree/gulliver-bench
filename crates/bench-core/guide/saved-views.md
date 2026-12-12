---
title: Saved views
about: Keeping a filtered view under a name, finding it again in the library, and what happens to it when its variant is shared and adopted.
---

# Saved views

A filter is gone when you untick it. A **saved view** keeps it: which things were chosen, the view they were shown
in, and what you had set, under a title. It is listed in the library, under **Views**, and choosing it there shows
it again.

## Keeping one

1. Tick **Filter** and choose what to keep (see *Filtering*).
2. Choose the view to show it in, and set it as you want it.
3. Press **Keep as a view…** in the filter's row, give it a title, and press **Keep**.

It goes into your own changes to the variant that is on screen. If common is on screen it goes into your variant
`draft`, which is then put on screen, as a change to common does.

The bench runs the filter before it keeps it. One that cannot be run, such as a query Gulliver cannot read, is not
kept, and the bench says why.

## Finding it again

**Views** in the library lists the saved views of the version on screen, between the schemas and the texts. One
that is only in a variant is marked as added. Choosing one opens what it is of, in the view it was kept in, with the
**Filter** row filled in as it was.

Change anything, press **Keep as a view…** again and keep the same title: your own view is written over.

**Remove** beside a view of your own takes it away. A view that is the shared variant's or common's has no
**Remove**: it is not yours alone.

## Made by asking

An agent can make a saved view from a request in words: from the window's own **Ask** box (see *Asking for a
view*), or from an agent you have connected yourself (see *Working with an agent*). Such a view keeps the words,
and shows them under its filter as **Asked for as:**. They stay with it when you change it and keep it again.

## It shows what the version holds

A saved view keeps the question, not the answer. Shown of common it is of what common holds; shown of a variant, of
what the variant holds. With **Compare** ticked it marks what the variant did to the things it keeps.

## It goes with its variant

A saved view is a small file, as a text is:

| where | whose |
|---|---|
| `changes/<your name>/<variant>/views/<name>.view.yaml` | yours |
| `variants/<variant>/views/<name>.view.yaml` | the shared variant's |
| `views/<name>.view.yaml` | common's |

- **Share** carries your views into the shared variant, where everyone sees them.
- **Adopt** makes the variant's views common's.
- **Of views of one name the nearest stands**: yours, then the shared variant's, then common's. So keeping a view
  of the name of a shared one does not change the shared one: yours stands in front of it until you share.

## It is checked

A saved view can go stale: the class it asks for is renamed, or the model it is of is taken away. The bench says so
in three places: a mark beside the view in the library, **Changes**, and `check`. What it reports:

- the file cannot be read;
- what it is a view of is not in this version;
- its filter names a class, a package or a link that nothing answers to, or its query is one Gulliver cannot run.

## In a text

A text can show a saved view as a picture, drawn each time the text is read:

```
![Who is unstaffed](view:saved/unstaffed-services)
```

## The file

```yaml
title: Services nobody owns
about: What the evening clinic would have to find an owner for.
of: model:@corner-clinic
select:
  form:
    classes: [Service]
    lacks:
      - link: ownedBy
        end: leaves
around: 1
show: flow
set:
  direction: DOWN
```

`of` is the schema or model. `select` and `around` are what `view` takes (see *Filtering*); without `select` the
view is of everything. `show` is the view it opens in, and `set` is whatever else `view` takes. `prompt` may hold
the words the view was made from, when an agent made it from a request.

You may write the file by hand. The bench lists it within a few seconds.

## From the command line

```
gulliver-bench call saved-views '{"variant": "draft"}'
gulliver-bench call save-view '{"variant": "draft", "title": "The services", "view": {"target": "model:@corner-clinic", "view": "table", "select": {"form": {"classes": ["Service"]}}}}'
gulliver-bench call view '{"saved": "the-services", "variant": "draft"}'
gulliver-bench render model:@corner-clinic '{"saved": "the-services", "variant": "draft", "view": "flow"}' --out services.svg
gulliver-bench call remove-view '{"variant": "draft", "name": "the-services"}'
```

- `save-view` takes the view as `view` takes it, and a `title`. `name` is made from the title unless you give one.
  It answers how many things the filter kept, with any warning.
- `view` with `saved` asks what the saved view kept. Anything else you say stands in place of it, so a saved view
  can be shown in another view, or compared with `against`.
- `saved-views` lists each view with `ask`: what to give `view`, with the version, to show it.
