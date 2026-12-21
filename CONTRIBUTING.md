# Contributing

Thank you for looking. Gulliver Bench has one maintainer, so please open an issue to talk over anything larger
than a fix before you spend time on it.

## Build it and check it

The [README](README.md#build-and-run-it) says what building needs and gives every step, with and without the
scripts. Before a pull request, everything that must hold is one command on macOS and Linux:

```bash
tools/check.sh
```

It checks the licences, builds the page and the program with warnings as errors, runs clippy, the documentation
and every test, and has Gulliver check the two examples. The README lists the same steps for a system with no
shell. A pull request needs all of it to pass. GitHub runs the same on each pull request, and builds the program
on macOS and Windows as well.

Nothing goes into `main` but by a pull request that the maintainer has approved.

Format first: `cargo fmt --all`, and `npm run format` in `web/`.

## What a change is held to

These are the project's own rules. [CLAUDE.md](CLAUDE.md) has them in full, with the reasons.

- **A feature is a command, a test and a guide topic.** Whatever the window can do, `call`, `mcp` and `serve` can do
  too, because all four run the same commands. A change to behaviour comes with a test, and with the guide
  (`crates/bench-core/guide/`) saying it.
- **The page holds no rules.** Everything that knows anything is Rust, in `bench-core`. The page, in `web/src`,
  asks and shows. Its types are written from the Rust (`tools/page-types.sh`), not by hand.
- **The bench writes in two places only**: a person's own changes, and a shared variant when it is shared. Common's
  own files change only when a variant is adopted.
- **Gulliver is used unchanged.** A fault or a want in Gulliver goes to [its repository](https://github.com/homephree/gulliver).
- **Code is written for a person to read.** A library before something hand-written; types before strings, and an
  enum before a bool; short functions; everything public documented; no `#[allow]`. rustfmt at 100 columns,
  Prettier for the page, clippy with nothing to say.
- **Nothing licensed goes in the repository**, and nothing real: the examples are invented, and stay so.
- **Words are plain.** The guide, the messages and the documents are written in everyday words, in British
  spelling.

`CHANGELOG.md` gets a line for anything a person using the program would notice. The maintainer sets the version.

## Sign-off

Sign your commits with `git commit -s`. That adds a `Signed-off-by` line, which certifies the
[Developer Certificate of Origin](https://developercertificate.org/): that you wrote the change, or have the right
to submit it under the project's licence.

## Licence

Contributions are accepted under the Apache License 2.0 (see [LICENSE](LICENSE)). A new dependency must be under a
licence `deny.toml` allows; the check says if it is not.

## Conduct, and safety

[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) says how people here are treated. A fault that matters for safety is
reported in private: [SECURITY.md](SECURITY.md).
