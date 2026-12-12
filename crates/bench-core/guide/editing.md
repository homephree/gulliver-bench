---
title: Editing
about: Turning Edit on, the changes that can be made to a model and to a schema, the list of changes, and undo.
---

# Editing

Turn **Edit** on in the bar. The properties pane is then where changes are made, and the row of the view's settings
has **Add…** for a new element or class.

Each edit is one **change**, written as one small file in your folder for the variant. The file's name says what it
did, and its first line says who made it and when. Common is not touched.

## What can be changed

On a model:

- **Add an element**: its id, its class and its name. It is selected once it is added, ready for its properties and
  links.
- **Set a property**: type the new value in the pane and press Return. It takes the place of what was there.
- **Take a value away**: the × beside a value.
- **Link** two elements, or **take a link away**: the × beside a link. Choose the link first: *To* then lists only
  the elements that link can hold, those of its class or of a kind of it, less the ones it is linked to already.
- **Remove** the selected element. The links to it go with it. **Put back** brings back one that was removed, as it
  stood.

On a schema:

- **Add a class**, with its package and what it is a kind of.
- **Add a property** to the selected class: its name and what it holds.
- **Set what a property allows**: what it holds, whether it must be there, whether there may be several.
- **Add a link type**, and **add a value** to a list of allowed values.
- **Describe** the selected class.

A thing that comes from a model or schema this one imports is changed there, not here; the bench says so. Taking a
class or a property away from a schema is not offered.

## The list of changes

**Changes** in the bar opens the variant's changes, newest first. **Undo** takes back your last one, by removing its
file. In a shared variant, a change of yours that nobody else reads yet is marked *yours, not shared yet*.

When the list has grown long, **Compact** makes it short again without changing what the variant says: see
*Compacting a variant*.

The files are ordinary Gulliver YAML. You may write or mend one in any editor; the bench follows the files and draws
again.

## Checked every time

After each change Gulliver checks what the change touches. A failure does not stop the work: it is shown beside the
change it came with. See *Reading a check*.

## From the command line

`change` makes one change. `do` names the operation and the rest is what it takes; `commands` lists them all.

```
gulliver-bench call change '{"target": "model:@corner-clinic", "change": {"do": "add-element", "id": "svc-evening", "class": "Service", "properties": {"name": ["Evening clinic"]}}}'
gulliver-bench call change '{"target": "model:@corner-clinic", "variant": "draft", "change": {"do": "set-property", "id": "svc-evening", "property": "description", "values": ["Two evenings a week."]}}'
gulliver-bench call changes '{"variant": "draft"}'
gulliver-bench call undo '{"variant": "draft"}'
```

The operations are `add-element`, `set-property`, `take-value`, `link`, `unlink`, `remove-element` and `put-back` on a
model; `add-class`, `add-property`, `allow`, `add-link-type`, `add-allowed-value` and `describe` on a schema.
