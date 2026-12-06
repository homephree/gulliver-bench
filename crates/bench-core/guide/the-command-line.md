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
gulliver-bench mcp bench.yaml           the commands as tools for an agent
gulliver-bench serve bench.yaml         the window's page in a browser on this computer, for development
gulliver-bench help                     this, and the list of commands
```

`--project FILE` names the project for `call`. `--as NAME` says who is asking. `--port N` moves `serve`.

## The commands

| command | answers |
|---|---|
| `project` | the open project: its title, what it is about, where its files are, whose changes these are |
| `library` | every schema and model with its files, the tests, and any file that could not be read |
| `contents` | one schema's classes or one model's elements, by package; takes `target` |
| `stamp` | a value that changes when the library's files do |
| `guide` | this guide: its topics, or one topic with `topic` |
| `commands` | this table, as data |

Arguments are a JSON object:

```
gulliver-bench call contents '{"target": "model:@corner-clinic"}' --project examples/corner-clinic
```

A command called without something it needs answers with how to call it.

## An agent

`gulliver-bench mcp bench.yaml --as NAME` serves the commands over MCP on standard input and output, for one person.
In Claude Code:

```
claude mcp add bench -- gulliver-bench mcp /path/to/bench.yaml
```

At this step every command only reads.
