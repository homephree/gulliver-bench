---
title: Views
about: Looking at a schema or a model as text, as a table or as a picture: which views there are, grouping by package, and moving around.
---

# Views

Choose a schema or a model in the list on the left and the bench shows it, to begin with as **text**. The bar above
says which **view** it is and lets you choose another. The bench keeps the view you choose: see *Finding your way*.

## Text, table and changes

| view | shows |
|---|---|
| Text | every thing with what it says and what it links to. A model with a legend is told in the order of its map's bands; anything else, package by package. A name that is a link selects that thing. See *The text, and documents* |
| Table | a model: a table for each class, a row for each element, a column for each property and each link. A schema: a table for each class, a row for each property |
| Changes | the text, of only what differs from common: every thing added, changed and removed, with what each said before. With **Compare** ticked, what differs from that version |

All three are of a schema and of a model. Choosing a name or a row selects the thing, as clicking a box does.

Any view can be of only some of the things: tick **Filter**. See *Filtering*, which also has the one view that is
only there with a filter, **Rows**.

## The views of a schema

The pictures:

| view | shows |
|---|---|
| Class map | classes as boxes with their properties, and the links between them |
| Inheritance | which class is a kind of which |
| Around a class | one class, what it refers to and what refers to it |
| Usage | each class with how many elements the models hold of it; what nothing uses is drawn pale |
| Overview | every class as a tile, to find a way into something large |
| Matrix | which class refers to which, as a grid |

## The views of a model

The pictures:

| view | shows |
|---|---|
| Flow | elements along the direction of their links |
| Map | elements in bands, top to bottom: see *The map* |
| Containment | elements nested by one link that you choose: what the link joins is drawn one inside the other |
| Neighbourhood | one element and what is linked to it, a step at a time |
| Trace | every path from one element to another, or everything downstream of one |
| Overview | every element as a tile |
| Matrix | how many links run from elements of one class to elements of another, as a grid |

*Around a class*, *Neighbourhood* and *Trace* start from one thing. Select it first, then choose the view; or select it
and press **Look around it** in the properties pane. Once one of them is drawn, selecting another thing, in the
picture, in the list or in the properties pane, draws it again from that thing, so you can walk from thing to thing.

## By package

**Group by** puts things in containers: by **package**, by **class** (a model's elements), or not at all. A model's
elements sit in the package of their class, as in the list on the left. Things whose class has no package are drawn
under *No package*.

Double-click a container to draw it **shut**, as one box that says how many things it holds; its links become the
box's. Double-click again to open it. **Shut all** and **Open all** do every container at once.

## A large model

A picture is drawn to be read, and one with hundreds of links is not. So the bench counts what a picture would
hold, and where that is more than a picture is read with (150 links, or 400 things) it does not draw it as it
stands:

- **It is drawn folded**: every package, or whatever the things are grouped by, shut as one box, with one link
  between two boxes standing for all the links between what they hold. Double-click the package you are reading
  to open it, and leave the rest shut.
- **Where there is nothing to fold, or folding is not enough, it is listed**: the things in tables, by package
  or class, each with how many links go into it and out of it. Select one and press **Look around it**.

A line at the top of the picture says which was done, with how much there was to draw. **Draw all of it** beside
it draws everything, however much: it is your choice, and the bench does as you say. A picture you have opened or
shut anything in is drawn as you left it.

The views to read a large model by are the **text**, the **overview**, and **Neighbourhood** and **Trace** from one
thing. Or show less of it: see *Filtering*.

Every model together (the heading **Models** in the library) is a large model like any other, and is folded or
listed the same way.

## What else can be set

- **Colour by**: by package or class, or by **the file that says it**, which shows how a model is spread across its
  files. The foot of the picture says what each colour means.
- **Properties**, **Links**, **Extends**, **Link names**: what is drawn in and between the boxes.
- **Layout** and **Direction**: how the picture is arranged. *Layered* follows the links; *Packed* ignores them and
  saves room.
- **Reach**: how many links out a view that starts from one thing goes.
- **Nest by** (Containment) and **To** (Trace) offer what is in the model you are looking at.

Each view starts with what suits it. What you set stays until you choose another view.

## Moving around

Slide two fingers on the trackpad to move the picture, or drag the ground. Pinch to make it larger or smaller about the
pointer. With a mouse, the wheel moves the picture up and down; hold Ctrl or ⌘ and turn it to make the picture larger
or smaller. **Fit** brings it all back into the pane.

The picture follows the files: when a file of the library changes, the bench draws the picture again and leaves it
where you put it.

## From the command line

`views` lists the views of a target with everything that can be set, the form each takes (a picture, a grid,
words or tables), and how much a picture may hold, as `budget`. `view` answers one; a picture comes as SVG, says
which containers are `shut`, and says in `over` if it was folded for its size. `shut` says which containers to
shut, and `"shut": []` draws everything open, however much there is. `gulliver-bench render` writes the SVG out, and with no
view named draws the first that is a picture:

```
gulliver-bench call views '{"target": "model:@corner-clinic"}'
gulliver-bench render model:@corner-clinic map --out map.svg
gulliver-bench render schema:@phase around '{"focus": "Service", "depth": 2}' > around-service.svg
```
