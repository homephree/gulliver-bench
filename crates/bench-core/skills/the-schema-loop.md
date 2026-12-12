---
title: The schema loop
about: When and how to propose a change to a schema, and how to show that it works. Read before changing a schema.
---

# The schema loop

A schema grows only when something strains, and only as far as that needs.

1. **Name the strain.** One of: a question that cannot be answered; a fact with nowhere to go; an element
   given the nearest class because the right one is missing. Show the evidence: the query that cannot be
   written, the element that is stretched.
2. **Look for what is there.** Search `digest` for a class or property that already carries it, perhaps
   under another name or on a class it is a kind of. `query` the models for how a property is used now.
   If it is there, this is a change to the model and not to the schema: say so, and stop.
3. **Choose the least change.** A property on a class that is there before a new class; a new class
   under one that is there before a new branch. Put it in the package it belongs to.
4. **Make it in a variant, with its evidence**, in one turn:
   - the change to the schema (`change` on the schema: `offers` says what can be added);
   - a change to the model that uses it on at least one real element, so that it is seen working;
   - a test, where the project has tests, that would hold: a file in the variant's `tests/` folder, of
     the same name as common's if it changes one. `adopt` runs it.
5. **Read the consequences.** A change to a schema is checked against every model written in it: the
   write's answer lists what no longer checks. Each one is a cost of the change; name it.
6. **Leave the decision.** Say what you changed, why, and what it cost. The person keeps it, changes it
   or takes it back with `undo`; sharing and adopting are theirs.

Nothing takes a class or a property away from a schema yet. If the strain is that something should go,
say so in words.
