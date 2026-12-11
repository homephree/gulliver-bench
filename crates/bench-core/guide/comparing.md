---
title: Comparing
about: How two versions differ, as a list, on the picture and in the checks.
---

# Comparing

Any two of common and the variants can be compared. Both are read by Gulliver as it reads anything, and the two
readings are set side by side. Nothing is worked out from the change files.

## On the picture

Choose a version in **Compare with…**, at the top of the window. Every picture is then drawn with what the version
on screen did, compared with the one you chose:

| | |
|---|---|
| green | **added**: only the version on screen has it |
| amber | **changed**: both have it, and it does not say the same or link to the same |
| red | **removed**: only the other version has it. It is drawn in, so you can see where it was |

Links are marked the same way. The key beside the picture says what the colours mean. Words, tables and the matrix
are not marked.

Choose **Compare with…** again to stop.

## As a list

**Differences** opens the whole comparison:

- under each schema and model, every class and element added, changed and removed. One that changed says what
  changed in it: a property, a link, its name, an element's class, a class's description, each with what it was and
  what it is. Click a name to go to it. One that was removed is shown in the version it is still in.
- **The check**: what Gulliver's check finds wrong in one version and not in the other. What is wrong only in the
  version on screen is what it broke; what is wrong only in the other is what it put right.

## What you compare is what you read

A variant you have changes of your own in is compared as you read it: with your changes. Somebody else comparing
the same two sees it without them until you share.

## From the command line

```
gulliver-bench call compare '{"to": "longer-hours"}'
gulliver-bench call compare '{"from": "longer-hours", "to": "evening", "target": "model:@corner-clinic"}'
gulliver-bench render model:@corner-clinic flow '{"variant": "longer-hours", "against": "common"}' --out compared.svg
```

`from` is common if not said. What `to` has that `from` has not is added.
