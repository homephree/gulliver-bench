---
title: Selecting and the properties pane
about: Clicking a thing to see what it is, its properties, which file says each, and its links; walking from one thing to the next.
---

# Selecting and the properties pane

Click a box in the picture, or a thing in the list on the left. It is **selected**, and the **properties pane** on
the right says what it is.

In the picture the thing and its links are lit, and what it is not linked to is dimmed.

## What the pane shows

- **What it is**: its name, its class, its package and its id. An element's class is a link: it opens the class in its
  schema.
- **Its properties**, each with **where it is said**: whose file it is (common's, a shared variant's, or yours), and
  the file. Hold the pointer over it for the whole path.
- **Links out** and **Links in**: what it points at, and what points at it. Each is a link; click it to select that
  thing instead.
- In a variant, **what became of it**: *added* or *changed* since common, or since the version **Compare with…**
  names, and for one that changed, what it said before and what it says now.

A **class** shows every property it has, its own and those it has because it is a kind of something else, with the
class each comes from. Its links out are what it extends and refers to; its links in are what extends it and refers to
it.

## Walking through a model

Click a link in the pane and the selection moves to the thing at its other end. That is how to walk: from a service to
the need it addresses, to the people who have that need.

**Look around it** draws the selected thing with what is linked to it: *Neighbourhood* for an element, *Around a
class* for a class. **Reach** in the bar takes the picture further out, a step at a time.

The × at the top of the pane selects nothing.

## When the file is not known

Gulliver keeps each file of a model apart, so the bench can say which file says a thing. Where Gulliver cannot say,
the pane says *file not known*.

## From the command line

`thing` answers what the pane shows. A thing is named by its id, the last part of its id, or its name:

```
gulliver-bench call thing '{"target": "model:@corner-clinic", "id": "svc-day-surgery"}'
gulliver-bench call thing '{"target": "schema:@phase", "id": "Service"}'
```
