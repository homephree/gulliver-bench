# Gulliver Bench

One desktop program for working on Gulliver schemas and models in variants. Private repository `homephree/gulliver-bench`.
Gulliver itself is a sibling checkout at `../gulliver` and is used unchanged.

## Read first

- [DESIGN.md](DESIGN.md): the whole design. §12 the order of building (B0 to B8), §13 the decisions taken, §14 what
  is left out and where it is kept.
- [docs/PROPOSAL.md](docs/PROPOSAL.md): the owner's proposal, as written. Do not edit it.

## Where the build stands (2026-12-06)

Nothing is built. The design is written and waits for the owner to read it and to answer §13.

## Working rules

These come from the owner and hold until they say otherwise.

- **Do not start a step until told to.** Finishing one step is not permission to begin the next.
- **Commit at the end of every turn that changes files, without being asked, and push to `origin`.** (The owner asked for the
  remote and for a commit every turn on 2026-12-06.)
- **Start clean.** Code comes from `../gulliver-expert` and `../gulliver-explorer` only at the step that needs it, as DESIGN.md
  §11 says. Do not change those two repositories.
- **The bench writes in two places only**: `changes/<person>/`, and `variants/` on share or compact. Common's own files only on
  Adopt. What everyone works from is called **common**, never main.
- **No git functions in the program** in this phase.
- **Nothing licensed goes in this repository.** Do not use the example schema in PHASe. Do not write into `../phase`. Corner
  Clinic, the demo and test project, is a small model in all of PHASe's core.
- **Names are plain and positive**: say what a thing is, in ordinary words.
- **React** for the page; everything that knows anything is Rust.
- **A feature is a command, a test and a guide topic.**
- Debug builds and tests with `-j 4`; long runs in the background.
