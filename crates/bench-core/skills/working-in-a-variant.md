---
title: Working in a variant
about: How to change a model or a schema for the person you act for. Read before the first change.
---

# Working in a variant

You act for one person. What you change goes into **their changes**, in a variant, as files they can read
and remove. Common is never written but by `adopt`.

## Before changing anything

1. `project` says who you act for and where the files are. `library` lists the schemas and models, and
   which schemas each model is written against.
2. `digest` says the schema whole. Use its class and property names exactly; do not invent one.
3. `variants` lists common and the variants. Ask the person which variant the work belongs in. If there is
   none, `new-variant` makes one, named for what it is for.
4. `contents` and `view` (the `text` view reads best) show what is there. `find` finds a thing by name.

## Making a change

- **Use `change`** for anything it can say: `offers` lists the operations and what each class may be
  given. Each change is one small file, numbered, in `changes/<person>/<variant>/`. `changes` lists them,
  and `undo` takes back the last.
- **Use `write-file`** only for what `change` cannot say: a text in `texts/`, a test in `tests/`, a change
  file written whole. The file must be inside `changes/<person>/<variant>/`; anywhere else is refused.
  `read-file` an existing change first, and follow its form.
- Give every new thing an id that says what it is (`svc-evening`, not `svc-2`), a name, and the properties
  its class asks for.

## After every change

Every write is answered with the variant's check. Read it (the skill `reading-a-check`):

- nothing wrong: go on;
- something wrong that your change caused: mend it now, with another change or by `undo`;
- `skipped` names the file you wrote: Gulliver could not make sense of it and passed it over, so what it
  says is not in the variant. Write it again, right, before anything else.

Do not leave a variant broken at the end of your turn without saying so.

## When the work is done

- Say what you changed, in the person's words, and what the check says.
- `new-text` starts a document from a view, and `write-text` writes it: explain the variant there, with
  links to the things it is about. `texts` says whether any link points at nothing.
- `share`, `compact` and `adopt` are the person's decisions. Do them when you are asked to, not before.
