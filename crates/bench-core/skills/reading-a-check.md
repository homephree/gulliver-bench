---
title: Reading a check
about: What each kind of finding in a check means and what to look at. Read when a write or `check` answers with something wrong.
---

# Reading a check

`check` and every write answer with what is wrong in a version, in four parts:

- `failures`: what Gulliver's check finds in a schema or a model. Each has the `target`, a `message` in
  Gulliver's words, and the `things` the message names.
- `texts`: links and pictures in the version's texts that point at nothing, each with its file and line.
- `skipped`: files Gulliver could not make sense of and passed over, each with why. What such a file was
  meant to say is not in the version: if you wrote it, write it again.
- `unreadable`: set when the version cannot be read at all. Nothing else is checked until that is mended.

Read each failure for three things: **which element or class**, **which property or link**, **which rule**.

| the message says | it usually means | look at |
|---|---|---|
| a value "which this model's view does not declare" | a link to an element that is not there: removed, misspelt, or in a model this one does not import | `find` the id; `changes` for what removed it |
| "has a type that is not declared in any given schema" | a class name no schema in use has | `digest` for the nearest class |
| a required property missing, or more values than allowed | the element does not fit its class | the class in `digest`; `offers` says what it may be given |
| a retract "matches nothing" | the thing to take away is not in what this version sees | the id's spelling; whether another change already took it |
| a file is `skipped` | YAML that is not well formed, or a key Gulliver does not know | `read-file` the file, and a change that works beside it |

- A failure **in a variant and not in common** is caused by what the variant changed. `compare` between
  common and the variant narrows it to a handful of things; `check` of `common` says whether it was there
  before.
- One cause often gives several failures: remove an element and every link to it is left pointing at
  nothing. Group them by cause.
- A property a class does not have is not caught by the check. If asked whether a model is right, say so.
- Mend the cause with the smallest change: put a thing back (`put-back`), take the link away (`unlink`),
  or `undo` the change that caused it. Then read the check again.
