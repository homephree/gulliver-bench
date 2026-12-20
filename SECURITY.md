# Security

## Reporting a vulnerability

Please report it in private, through GitHub: **Security → Report a vulnerability** on this repository. Do not open
a public issue for it. Say which version (`gulliver-bench --version`), what you did, and what happened. Expect an
answer within a week.

Only the latest release is fixed.

## What the bench trusts, and what it does not

Gulliver Bench is a desktop program for one person. It reads a project, which is a folder of files, and writes that
person's changes into it. It answers the same commands from its window, from a terminal, to an agent over MCP and,
with `serve`, to a browser on the same machine. This is what it is built to hold to; a way round any of it is in
scope.

| | what holds |
|---|---|
| **A project someone hands you** | Opening it runs nothing of the project's. Its schemas, models, legend, views and texts are read as data. Markdown a person wrote is shown with its HTML escaped, in a text and in the guide. A file is written only inside your own changes (`changes/<you>/…`), or a shared variant when you share; a path or a link that leads out of there is refused. |
| **The window** | The page is the program's own. A content security policy lets it load only its own files: no script from text, no script, picture or frame from another site. |
| **`serve`** | It listens on this machine only, answers only a request that names this machine, and answers a call only from its own page: a call sent by a page of another site is refused. **It has no sign-in.** Whoever can reach the port is the person it was started for, so it is not for a shared machine, and not to be put on a network. |
| **`mcp`** | It speaks on standard input and output to the program that started it, as the person named. |
| **Asking in words** | The bench runs Claude Code, found on the path or named in `GULLIVER_BENCH_ASKER`, in the project's folder, with the bench's own read commands and `save-view` as its only tools. The bench keeps no key and no sign-in of its own. What the question and the project's files say reaches that program. |
| **The network** | The bench itself uses none. `gulliver fetch`, which is Gulliver's and is run by a person, does. |

## Known, and not yet closed

- `open`, `survey` and `new-project` take any folder on the machine: that is what they are for. `new-project`
  writes two small files in the folder it is given and changes nothing that is there.
- `reveal` shows a file in the computer's file manager and answers with its whole path. It takes a path from the
  project's folder and does not hold it inside the project, so it can be made to show, and to say whether there
  is, any file the person can see. It opens nothing.
- A project's library names the files Gulliver reads, and may name files outside the project. They are read as
  schemas and models, and `read-file` answers with the text of any file the library reads.
- Very large or deeply nested files are not bounded beyond what the libraries underneath do.
- The packages for macOS and Windows are not signed.

Of particular interest: a project that makes the bench run something, write outside a person's changes, or send
anything anywhere; and a page of another site that makes a served bench act.
