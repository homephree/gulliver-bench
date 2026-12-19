---
title: Sharing a variant
about: Moving your changes to where everyone on the project reads them, and what happens when two people change the same thing.
---

# Sharing a variant

Your changes to a variant are yours alone, in `changes/<your name>/<variant>/`, until you **share** them. Sharing
moves those files into `variants/<variant>/`, numbered after any that are there, where everyone who can read the
project folder reads them.

## How

Open **Changes** while the variant is on screen. When you have changes of your own in it, the sheet has a **Share**
button.

- A variant that is not shared yet is asked for a name to share it under and a line saying what it is for. `draft`
  must be given a name of its own; any other keeps its name unless you give another.
- A variant that is shared already keeps its name. Your changes are folded in after what is there. Until then the
  list marks each of them *yours, not shared yet*.

When it is done the sheet closes, and a line at the foot of the window says where your changes now are.

Once it is shared, your own folder for it is gone, and the selector shows the variant as shared.

## Changing a shared variant

Anyone may change a shared variant. Choose it, turn **Edit** on and change it as you would your own. Your changes
land in your own folder for it, seen only by you, until you share them in turn. **Undo** takes back only your own
changes that are not yet shared.

## When a fold would overrule

Sharing is a fold like any other in Gulliver: where two files say different things of the same property, the later
one wins. So before it writes, the bench looks for anything your changes say otherwise that **someone else** put in
the shared variant: the same property or link of the same thing, a thing they added that you take away, a thing
they took away that you put back.

If it finds any, **nothing is shared**. The sheet lists each one: the thing, what it is about it, what the variant
says now, what it would say, and who put it there. Then it is your choice:

- talk to them, change your mind, **Undo**, and share again; or
- **Share all the same**, and yours wins.

What you shared yourself you may change again without being asked.

A test file you changed for the variant, in a `tests/` folder of your own changes to it, is shared with it (see
*Adopting a variant*). So are the variant's texts (see *The text, and documents*) and its saved views (see *Saved views*).

## With no server

"Everyone on the project" is everyone who can read the project folder: a shared drive, or a repository the team
keeps by hand. The bench runs no git commands. If the folder is in a repository, sharing is the moment to commit,
and pushing is what gives it to the others: see *In a codespace*.

## From the command line

```
gulliver-bench call share '{"variant": "draft", "name": "longer-hours", "about": "Opening longer."}'
gulliver-bench --as ben call share '{"variant": "longer-hours"}'
gulliver-bench --as ben call share '{"variant": "longer-hours", "overrule": "write"}'
```

The answer says whether it was `written`, the `files` as they are (or would be) in the shared variant, and what it
`overrules`.
