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

## When a file cannot be read

A file with a mistake in it is left out, and the library says so at the top of the list with Gulliver's reason. Mend
the file and the list follows: the bench looks at the files again every few seconds.

## Tests

The project's tests are listed under the library. They are common's regression tests: what the agreed model must say.
