---
title: The command line
about: Running the bench without its window, every command by name, and connecting an agent.
---

# The command line

Everything the window does is a **command** with a name. The same commands answer from the command line and to an
agent, so nothing can be done one way and not another.

```
gulliver-bench                          the window, on the project this folder is in or the last one opened
gulliver-bench path/to/bench.yaml       the window, on that project
gulliver-bench call NAME [ARGUMENTS]    one command, answered as JSON
gulliver-bench render TARGET [VIEW]      a view as SVG, or as Markdown when it is words, on standard output or into the file `--out` names
gulliver-bench mcp bench.yaml           the commands as tools for an agent
gulliver-bench serve bench.yaml         the window's page in a browser on this computer
gulliver-bench help                     this, and the list of commands
```

`--project FILE` names the project for `call`. `--as NAME` says who is asking. `--port N` moves `serve`; `--port 0`
has it take any port that is free, and it says which.

`gulliver-bench` here is the program itself. Where it is once installed, and how to have it answer to that name in
a terminal, is in *Installing the program*.

## The commands

| command | answers |
|---|---|
| `project` | the open project: its title, what it is about, where its files are, whose changes these are |
| `open` | opens another project; takes `project`, a project file or its folder. Needs no project open |
| `survey` | what a `folder` holds that a project could be made of. It writes nothing, and needs no project open |
| `new-project` | makes a `folder` into a project and opens it; takes `title`, `about` and `library`. *Opening a project* says how |
| `library` | every schema and model with its files, the tests, and any file that could not be read; may take `variant`, as `contents`, `views`, `view`, `selectable`, `thing`, `find` and `offers` may |
| `contents` | one schema's classes or one model's elements, by package; takes `target` |
| `views` | the views there are of a `target`, what can be set about each, and how much a picture may hold |
| `view` | one view of a `target`: words, tables, a picture as SVG, or the matrix as a grid. A picture too large to read is folded, or listed as tables. *Views* says what it takes, and *Filtering* how it shows only some things |
| `selectable` | what a selection of a `target` can name: classes, packages, links, and the viewpoints that apply. *Filtering* says how `view` takes one |
| `thing` | one class or element: its properties, which file says each, its links out and in; takes `target` and `id` |
| `find` | things anywhere on the library whose name or id holds `text` |
| `reveal` | shows a `file` of the project in the computer's file manager |
| `variants` | common and every variant you can read, with what each is for |
| `new-variant` | makes a variant of your own; takes `name` and `about` |
| `change` | makes one change to a `target`, in a `variant`. *Editing* lists the operations |
| `changes` | a `variant`'s changes, newest first, with what its check finds wrong |
| `undo` | takes back your last change to a `variant` |
| `share` | moves your changes to a `variant` to where everyone reads them; lists what it would overrule first |
| `adopt` | folds a shared `variant` into common, under common's tests and a proof; writes only with `write: yes`, and where an id clashes with another variant's only with `clash: adopt` |
| `texts` | the texts of a `variant`: Markdown that points at the model, each with whose it is and how many of its links point at nothing |
| `new-text` | starts a text from a view of a `target`; takes `variant`, `view`, `title`, `name`. It does not write over a text |
| `read-text` | one text by `name`: as it is written, as HTML with its links found, and what points at nothing |
| `write-text` | writes a text of your own; takes `variant`, `name` and the whole file as `markdown` |
| `saved-views` | the saved views of a `variant`: each with whose it is, what it is of, what to ask `view` to show it, and what is wrong with it |
| `save-view` | keeps a view under a `title` among your own changes; takes `variant`, the view as `view` takes it, and optionally `name`, `about`, `prompt` |
| `remove-view` | takes away a saved view of your own, by `variant` and `name` |
| `compact` | replaces a `variant`'s changes (`of`: `mine` or `shared`) with the fewest files that say the same, if it can prove they do |
| `compare` | how two versions differ, `from` one `to` another: what was added, removed and changed, and the checks |
| `check` | what Gulliver's check finds wrong in a `variant`: in one `target`, or in every schema and model, in its texts' links, and in its saved views |
| `query` | asks a `target` a question in SPARQL (`query`): a SELECT's rows or an ASK's answer. *Working with an agent* has an example |
| `digest` | a schema said whole, in Markdown: every class and property. `package` narrows it; `detail: names` gives class names alone |
| `read-file` | one `file` of the project as text, named from the project's folder. Not another person's unshared changes |
| `write-file` | writes one `file`, whole (`text`), inside a variant of your own changes, and answers with the variant's check. Anywhere else is refused |
| `offers` | what can be added or set: the classes, the properties a thing may have, what was removed |
| `suggest-id` | an id for a new element of a `class` and a `name`, or for one to be renamed (`renaming`): free in every variant you can read |
| `stamp` | a value that changes when the library's files do, or a text of the variant |
| `guide` | this guide: its topics, or one topic with `topic` |
| `skill` | the skills an agent works by: the list, or one skill's method with `name` |
| `commands` | this table, as data |

Arguments are a JSON object:

```
gulliver-bench call contents '{"target": "model:@corner-clinic"}' --project examples/corner-clinic
```

A command called without something it needs answers with how to call it.

`call NAME ARGUMENTS --parts` prints the answer in parts, each a line of JSON, as the bench has it ready. A view
that is words comes as its beginning, a part for each section, and its end; any other answer is one part.

## A picture as a file

`render` draws a view and writes the SVG. It takes the target, then the view's name, then anything `view` takes as a
JSON object:

```
gulliver-bench render model:@corner-clinic flow --out flow.svg --project examples/corner-clinic
gulliver-bench render schema:@phase around '{"focus": "Service"}' > around-service.svg
gulliver-bench render model:@corner-clinic flow '{"variant": "longer-hours", "against": "common"}' --out compared.svg
```

Without `--out` the SVG goes to standard output. The file is written where you say; the bench does not keep it.

A view that is words is written as Markdown, each name a link to its thing as a text writes one:

```
gulliver-bench render model:@corner-clinic text > corner-clinic.md
```

## In a browser

`gulliver-bench serve bench.yaml` puts the window's page at `http://127.0.0.1:8796`, for any browser on this computer.
It is the same page as the window's, and is in the program. It listens to this computer only, and answers only a
request that names it as `localhost` or `127.0.0.1`: it is not a server for a team. A call is answered
only from the bench's own page, or from a program that is no browser: one sent by a page of another site is refused.

The commands are there as well, for anything that speaks HTTP. A command is a `POST` to `/call/` and its name, with
its arguments as a JSON body:

```
curl -X POST http://127.0.0.1:8796/call/contents -d '{"target": "model:@corner-clinic"}'
```

A `POST` to `/parts/` and the command's name answers in parts, each a line of JSON, as `--parts` prints them.

The answer is the command's answer, as JSON. A call that is turned away says what kind of failure it is and why, as
`{"kind": "...", "error": "..."}`, with the status that fits. The kind is for a program to go by; the sentence is for
a person, and its wording may change.

| Status | Kind | When |
|---|---|---|
| 400 | `invalid` | the call is wrong in itself: the arguments are not JSON, one is missing, or one has a value it cannot have |
| 403 | `not-allowed` | the bench does not let that be done: a file written outside your own changes, another person's changes read |
| 404 | `no-such-command` | there is no command of that name |
| 404 | `not-found` | what the call names is not there: the schema or model, the thing, the view, the topic |
| 404 | `no-project` | no project is open, and the command is about one |
| 409 | `project` | the project's own files stop the call: Gulliver cannot read the library, or the legend cannot be read |
| 500 | `internal` | the bench itself failed |

`call` writes the same JSON on standard error, and ends with a status that is not zero. To an agent, the sentence
is the text of the tool's result and the same JSON its structured content. Anything wrong with how the program
itself was started is said in a sentence.

## An agent

`gulliver-bench mcp bench.yaml --as NAME` serves the commands over MCP on standard input and output, for one person.
In Claude Code:

```
claude mcp add bench -- gulliver-bench mcp /path/to/bench.yaml
```

An agent's changes go where that person's do: into a variant, under `changes/NAME/`. It is offered every command but the four
that reach beyond the open project (`open`, `survey`, `new-project`, `reveal`), and can write nowhere else.
*Working with an agent* says what it can do and what it is told.
