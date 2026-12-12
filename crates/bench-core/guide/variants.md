---
title: Variants and your changes
about: Common, variants of it, your own folder of changes, and how to make and choose a variant.
---

# Variants and your changes

**Common** is what everyone on the project works from. The bench never edits it as you work. Every change you make
goes into a **variant**: a named set of changes on top of common.

A variant is a folder of small files, read after common's. Your own changes to it are kept in your own folder,
`changes/<your name>/<variant>/`, and nobody else sees them until the variant is shared.

## Choosing what is on screen

The selector at the top of the window says what you are looking at: **common**, or a variant. Choose another and
everything on screen is read again as that variant: the library, the pictures and the properties pane.

## Your first change

If you change something while looking at common, the change goes into a variant of your own called **draft**, and the
window moves to it and says so. From then on you are in a variant like any other.

## A new variant

**New variant** asks for a name and a line saying what the variant is for, and makes its folder. The name is the
folder's name, so it is letters, digits, `-`, `_` and `.`.

## What becomes of a variant

- **Editing** says how changes are made, listed and undone.
- **Sharing a variant** moves your changes to where everyone on the project reads them.
- **Compacting a variant** makes a long list of changes short again.
- **Adopting a variant** folds a shared variant into common, and **Comparing** shows how any two versions differ.

## From the command line

```
gulliver-bench call variants
gulliver-bench call new-variant '{"name": "evening-opening", "about": "Opening two evenings a week."}'
gulliver-bench call contents '{"target": "model:@corner-clinic", "variant": "evening-opening"}'
```

`library`, `contents`, `view`, `thing` and `stamp` each take `variant`. Without it they read common.
