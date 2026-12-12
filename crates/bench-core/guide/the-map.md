---
title: The map
about: A model in bands a room can read, and the legend file that says which class sits in which band.
---

# The map

The **Map** is a view of a model in **bands**, top to bottom: the people at the top, then what they need, down to the
systems underneath. It is the picture to put in front of people who do not read models.

The bands are not in the schema. The project says them, in a file called the **legend**, and names that file in its
project file:

```yaml
# bench.yaml
legend: legend.yaml
```

```yaml
# legend.yaml
title: Corner Clinic, from the people to what serves them
name: name            # the property that is a thing's name
abreast: 5            # how many things side by side before a band wraps into another row
bands:                # top to bottom
  - title: People
    classes: [Population]
  - title: What they need
    classes: [Need, Condition]
  - title: Services
    classes: [Service]
links:                # optional: only these links are drawn, in these words
  realisedBy: rests on
```

- A class sits in the **first band that lists it**. A class no band lists is left off the map; it is still in every
  other view.
- A band with nothing in it is not drawn.
- Without `links:`, every link between things on the map is drawn under its own name.
- Links that run up the page are drawn as they are; the bands keep their order whichever way the links point.

A project with no legend has no map, and choosing the view says how to write one. Another schema needs another
legend, not another program.

The same bands order the text of a model: see *The text, and documents*.
