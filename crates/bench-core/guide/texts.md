---
title: The text, and documents
about: Reading a model as a story in the order of its map, and writing documents that point at the model.
---

# The text, and documents

## The text

A schema or a model opens as **text**: every thing with its name, what kind of thing it is, what it says, and its
links as plain sentences ("is realised by Appointments system"). Every name is a link that selects the thing.

The text is written by rule from the model. The same model always gives the same words, and nothing but the model
decides them.

- **A model in a project with a legend is told as a story in the order of the map's bands**, first to last: in
  Corner Clinic, the people, what they need, what is proposed, the services, who does the work, the systems. So the
  text reads the way the map does. Things the legend places in no band come last, under *Not on the map*.
- **A model with no legend, and any schema, is told package by package.**
- A link is said in the legend's words where the legend names it (`links:` in the legend file), and otherwise by its
  own name set out as words.

The text arrives **in reading order, section by section**, so a large model starts to read at once.

## A document

A document is a Markdown file that points at the model. It is where you explain: why a variant is proposed, what a
map shows, what a reader should take from it.

**Make a text of this**, under **Texts** in the list on the left, starts one from what is on screen: the words as
Markdown, or the picture. Give it a title in the box above the button first, or it takes the view's. It goes into your own changes to the variant, in a `texts/` folder; looking at common, it goes into
your variant `draft`. From then on the file is yours. The bench never writes over it.

```markdown
---
title: Why evening opening
view: text of @corner-clinic
---
The [evening clinic](@corner-clinic#svc-evening) meets the need for
[appointments outside working hours](@corner-clinic#need-out-of-hours).

![Who is affected](view:flow)
```

- **A link to a thing** is the id of its schema or model after `@`, then `#` and the last part of the thing's id.
  Select the thing and choose **Link to this** while you are writing, and the bench puts the link in.
- **A picture is a view**, drawn from the model each time the text is read: `view:` and the view's name. It is a
  view of the schema or model the text was made from (`view:` in the lines at the top); to show another, name it,
  `view:map@corner-clinic`. A view that starts from one thing names the thing: `view:neighbourhood@corner-clinic#svc-evening`.
  A saved view is named after `saved/`: `view:saved/unstaffed-services` (see *Saved views*).
- The lines between `---` at the top say what the text is called and what it was made from.
- HTML written into a text is shown as it is written, and never run. Only a web address is followed out of a text.

Texts are listed on the left, under the schemas and models. Open one to read it; **Write** opens it for writing,
and **Save** keeps it. You can as well open the file in any editor: the bench follows the file.

## Texts are part of the variant

- **Links are checked.** A link to something that is no longer in the variant, or a picture of a view that cannot be
  drawn, is reported with the file and the line: under the text, and in **Changes** beside the model's own checks.
- **A thing lists the texts that mention it**, in its properties, under *Mentioned in*.
- **A text is shared with its variant**: sharing moves it to `variants/<variant>/texts/`. A text of the same name
  nearer to you stands in place of one further off: yours, then the shared variant's, then common's. The list says
  whose each is, and whether it is new or differs from common's.
- **A text is adopted with its variant**: it becomes common's, in the project's `texts/` folder.

To take a text away, remove its file. The list says where it is.

## From the command line

```
gulliver-bench call view '{"target": "model:@corner-clinic"}' --parts
gulliver-bench render model:@corner-clinic text > corner-clinic.md
gulliver-bench call new-text '{"target": "model:@corner-clinic", "variant": "longer-hours", "title": "Why evening opening"}'
gulliver-bench call texts '{"variant": "longer-hours"}'
gulliver-bench call read-text '{"variant": "longer-hours", "name": "why-evening-opening"}'
```

`--parts` prints an answer in parts, each a line of JSON, as the bench has it ready: `begin`, then a `section` for
each band or package, then `end`. `render` writes a view that is words as Markdown.

`read-text` answers the text as it is written (`markdown`), as HTML with its links found (`html`), and its
`problems`, each with its `line`. `write-text` takes the whole file back as `markdown` and answers the same.
