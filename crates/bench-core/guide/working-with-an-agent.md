---
title: Working with an agent
about: Connecting Claude Code, or any other agent, to a project, what it can and cannot do there, and how to see what it did.
---

# Working with an agent

An agent, such as Claude Code, can work on a variant beside you. It reaches the bench over MCP, acts **for one
person**, and is held to what that person's changes are: it can read everything in the project and write only in
that person's own changes.

## Connecting one

`gulliver-bench mcp` serves the bench's commands as tools, on standard input and output. In Claude Code:

```
claude mcp add bench -- gulliver-bench mcp /path/to/bench.yaml --as ann
```

or in a project's `.mcp.json`:

```json
{
  "mcpServers": {
    "bench": {
      "command": "gulliver-bench",
      "args": ["mcp", "/path/to/bench.yaml", "--as", "ann"]
    }
  }
}
```

`gulliver-bench` is the program itself: where it is once installed is in *Installing the program*. Give its
whole path as the command if a terminal does not know it by name.

`--as` says whose changes the agent writes. Give it your own name to have it work in your variants; give it a
name of its own (`--as claude`) to keep its work apart until it shares it.

Keep the window open on the same project. The bench looks at the files every few seconds, so what the agent
changes is drawn as it is made, and **Changes** lists each change it wrote.

## What it can do

| it can | with | limit |
|---|---|---|
| read anything in the project | `library`, `contents`, `view`, `thing`, `find`, `query`, `check`, `compare`, `texts`, `saved-views`, `read-file`, `digest` | common, every shared variant and that person's own changes. Not another person's unshared changes |
| change that person's changes | `change`, `undo`, `new-text`, `write-text`, `save-view`, `remove-view`, `write-file` | a file is written only inside `changes/<person>/<variant>/`. Anything else is refused |
| act for the person | `new-variant`, `share`, `compact`, `adopt` | the same commands the window's buttons call |

- **The limit on writing is the bench's, by path.** It is not an instruction the agent is trusted to follow. A
  write to common's files, to a shared variant's folder, to another person's changes, or out of the project by
  `..` or a link, is refused as `not-allowed`, and nothing is written.
- **Every write is answered with the variant's check**, so the agent sees what it broke: what Gulliver finds
  wrong in the schemas and models, the links in the texts that point at nothing, and, if the file it wrote
  cannot be read at all, that.
- It has no shell and no git through the bench. Common changes only by `adopt`, which common's tests guard.
- `open`, `survey`, `new-project` and `reveal` reach beyond the open project, and are not offered to an agent.

## What it is told

When it connects the agent is told whom it acts for, these limits, what is on the library, and the names of
every schema's classes. Two commands give it the rest:

- `digest` says a schema whole: every package, every class with what it is for, every property with what it
  holds. It is made from the schema as Gulliver reads it, so it is never out of date.
- `skill` lists the skills, and gives one: `working-in-a-variant`, `querying`, `making-a-view`,
  `reading-a-check` and `the-schema-loop`. A project may add its own, or replace one of these, as Markdown files in a `skills/`
  folder beside the project file.

Both are commands like any other: `gulliver-bench call digest '{"target": "schema:@phase"}'` shows you what the
agent reads.

## Asking it for something

Say which variant the work belongs in, or ask it to make one. Then ask in your own words: "add an evening
clinic that the appointment book supports, in a variant called evening". A careful agent will read the digest,
make the changes with `change`, read the check after each, and tell you what it did.

To see it: choose the variant in the window. To undo it: `undo` takes back the last change, and the files are
in `changes/<person>/<variant>/` to read or remove. To keep it: **Share**, and later **Adopt**, are yours.

## Asking it for a view

Ask in your own words for a view of some of the things: "a view of every service nobody owns, in the evening
variant". The agent finds the filter that says it (boxes where they can say it, a query where they cannot), tries
it, and keeps it as a saved view with `save-view`. Within a few seconds it is listed under **Views** in the
window, in the variant you named.

- Open it as any saved view. Under its filter the bench shows **Asked for as:** and your words, so a view always
  says where it came from.
- It is yours to change: alter the filter or the view, and **Keep as a view…** under the same title writes it
  again. It still says what it was first asked for as.
- The agent is asked nothing when the view is drawn. What it kept is a filter, and the bench runs it, so the same
  model gives the same view every time.

The skill `making-a-view` is the method the agent follows. *Saved views* says what a saved view is.

The window can do the same without your leaving it: **Filter**, then **Ask**. See *Asking for a view*.

## Asking a question in SPARQL

`query` asks a schema or a model a question no view answers:

```
gulliver-bench call query '{"target": "model:@corner-clinic",
  "query": "SELECT ?s WHERE { ?s a default:Service FILTER NOT EXISTS { ?s default:ownedBy ?o } }"}'
```

It answers a SELECT's rows (200 unless `limit` says otherwise) or an ASK's answer, with Gulliver's warnings:
a name that occurs nowhere is nearly always a wrong prefix. The skill `querying` says how the data is shaped.
