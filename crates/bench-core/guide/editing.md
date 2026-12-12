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

- **Add an element**: its class and its name. The bench proposes its id from the two, written as the model writes
  the ids of that class (`svc-evening-clinic`), and you may write another. It is selected once it is added, ready for
  its properties and links.
- **Set a property**: type the new value in the pane and press Return. It takes the place of what was there.
- **Take a value away**: the × beside a value.
- **Link** two elements, or **take a link away**: the × beside a link. Choose the link first: *To* then lists only
  the elements that link can hold, those of its class or of a kind of it, less the ones it is linked to already.
- **Remove** the selected element. The links to it go with it. **Put back** brings back one that was removed, as it
  stood.
- **Change the class** of the selected element. It keeps its id, its values and its links; the check says which of
  them the new class does not allow.
- **Rename** the selected element: give it another id. The bench proposes one from its class and name. Its values
  and every link with it go with it, and a comparison shows one element whose id changed, not one removed and one
  added. A text that names the old id is listed among the links that point at nothing.

## Ids

An element's id is its own in its model: an element lands in the model that is open, and in the package of its
class. The bench refuses an id the model has, or had and removed. It cannot see what other people have not shared,
so two people may each give a new element the same id:

- an id that another variant you can read has given is never proposed, and if you write it all the same the bench
  says which variant has it;
- when both are in one shared variant, the second to **Share** is told theirs would overrule the first's, and
  nothing is written until they say so. **Rename** keeps the two apart;
- when they are in two variants, adopting the first lists the id and the other variant, and writes nothing until
  one is renamed or you say they are the same thing (see *Adopting a variant*).

On a schema:

- **Add a class**, with its package and what it is a kind of. A class's name is its id. Its package is said once:
  Gulliver adds a second package to the first and does not replace it, so moving a class is done in the file that
  declares it.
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

`suggest-id` proposes an id for a class and a name, and with `renaming` for an element that has one:

```
gulliver-bench call suggest-id '{"target": "model:@corner-clinic", "class": "Service", "name": "Evening clinic"}'
gulliver-bench call change '{"target": "model:@corner-clinic", "change": {"do": "rename", "id": "svc-evening", "to": "svc-evening-clinic"}}'
gulliver-bench call change '{"target": "model:@corner-clinic", "variant": "draft", "change": {"do": "change-class", "id": "proc-consult", "class": "Service"}}'
```

The operations are `add-element`, `set-property`, `take-value`, `link`, `unlink`, `remove-element`, `put-back`,
`change-class` and `rename` on a model; `add-class`, `add-property`, `allow`, `add-link-type`, `add-allowed-value` and `describe` on a schema.
