---
title: The library and packages
about: The list on the left: schemas, models, the files that make each up, and their things by package.
---

# The library and packages

The **library** is everything Gulliver reads for the project: the schemas and the models. The project's `gulliver.yaml`
says which files those are. The list on the left of the window shows them, models first, then the schemas, then the texts and common's tests.

Each schema and model has an **id**. One id may be written across several files, and Gulliver reads them as one. The
number beside an id is how many files make it up; open it to see them.

## By package

A **package** is where a class sits in its schema. In PHASe the packages are its concerns: Interest, Operations,
Policy, Planning and Investment, Control, Delivery, Evidence and Research.

- A **schema** opened in the list shows its classes under their packages.
- A **model** shows its elements under the package of each element's class. A service is under Operations because the
  class Service is.

Things whose class has no package are listed last, under *No package*.

When a project keeps one file for each package, the files and the packages line up, and a model is easy to find your
way around. Corner Clinic is kept that way.

## Every model together

Where a project has more than one model, click the heading **Models** to look at all of them as one, and then
show less of it with the **Filter**: every service in any model, or everything that says "record". It is named
`model:@all-models`, and every view, the filter, `query` and a saved view take it as they take a model.

- A thing that several models share (one imports another) is there once.
- It is large, so a picture of it opens **folded**, a box for each package with how many things it holds, or
  **listed**: see *Views*, under *A large model*. Nothing is drawn that is too much to read, so opening it does
  no harm however large the project is. Filter it down and the picture is drawn whole.
- It is looked at and asked of, and not changed: a change is made to the model the thing belongs in.
- No file of the project says it. The bench makes it, outside the project, as a model that imports each of the
  others. A project that writes a model called `all-models` of its own keeps its own.

## When a file cannot be read

A file with a mistake in it is left out, and the library says so at the top of the list with Gulliver's reason. Mend
the file and the list follows: the bench looks at the files again every few seconds.

## Tests

The project's tests are listed under the library. They are common's regression tests: what the agreed model must say.
