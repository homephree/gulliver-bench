---
title: Asking for a view
about: Saying in your own words what you want to see, in the window, and having the bench keep it as a saved view. What it needs, what it runs, and what it can and cannot do.
---

# Asking for a view

Tick **Filter**, choose **Ask**, and say what you want to see: "every service nobody owns", "the systems the
evening clinic would rest on". Press **Ask**. In a minute or so a saved view opens that shows it, listed under
**Views** in the variant you were in (asked while looking at common, it goes into your own variant `draft`).

Under its filter the view says **Asked for as:** and your words. It is a saved view like any other: change its
filter or how it is shown and keep it again, or remove it. See *Saved views*.

## What it needs

**Claude Code**, installed on this machine and signed in. The bench has no model of its own and keeps no key: it
runs the `claude` program you already use, with your sign-in, once for each request. Without it, **Ask** says so.

To have another program asked in its place, name it in the environment variable `GULLIVER_BENCH_ASKER`. It is run
as Claude Code is.

## What happens

1. The bench starts Claude Code with no terminal, connected to this bench for you (see *Working with an agent*),
   and tells it your words, the variant, and what you are looking at.
2. It follows the skill `making-a-view`: it reads what can be selected, finds the filter that says what you asked
   (boxes where they can say it, a query where they cannot), tries it, and keeps it with `save-view`.
3. The bench sees the view among your own, and opens it. What the agent said is shown at the foot of the window.

What you get is a **filter**, and the bench runs it. Nothing is asked of a model when the view is drawn, so the same
model gives the same view every time, and it costs nothing to open again.

## What it can and cannot do

- It can **read** the project: the library, the schemas, the models, the saved views.
- It can **keep a view** in your own changes. That is the only thing it can write: it is given no tool that
  changes a model, a schema or a text, none that shares or adopts, and none that reads or writes a file.
- It asks you nothing back. Where your words can be read two ways it takes the likelier, and says which.
- It is stopped after five minutes.
- If it keeps nothing, what it said tells you why: most often the words name something the model does not have.

A view that is not what you meant is yours to mend in the boxes, or ask again in other words.

## From the command line

```
gulliver-bench call ask '{"prompt": "every service nobody owns", "variant": "evening", "wait": "yes"}'
```

`ask` answers at once with the request's number and `"stage": "asking"`; with `"wait": "yes"` it answers when the
agent has finished. `asked` takes the number and says how far it has got: `asking`, `answered` with what the agent
said and the views it `kept`, or `failed` with why. Neither is offered to an agent.
