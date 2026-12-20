# Northvale Home First

**Everything here is invented:** the place, the four organisations, the people, the evidence and every figure. It is
meant to read like a real health and care system, and is none.

Northvale (620,000 people, three towns and a rural vale) spends most of its money on hospital beds, while the people
who use them most would rather be at home. **Home First** is a five-year programme to make care at home the default.
The project is the system as it is today, the change, the two options not taken, a business case, and a board paper.

It is the bench's **large** example (DESIGN.md §10): four models, the largest of some two hundred things with over
three hundred links between them, written
in [PHASe](https://github.com/homephree/phase)'s core, mixins and business case profile, with a small profile of its
own. Corner Clinic, beside it, is the small one. Northvale is here to try the bench at size: a model too large to
read as one picture opens folded, package by package.

```bash
gulliver-bench examples/northvale
```

## What is here

```
bench.yaml, gulliver.yaml      the project file, and the library: PHASe at a version (gulliver fetch), then this folder
legend.yaml                    the bands of the map, and of the text: people, what they need, services, who does the work, systems
models/today/                  id northvale-today: the system as it is (2026)
models/home-first/             id northvale-home-first: imports today, and is the change on it, a file for each
                               concern and one for each stage of the programme
models/options/                ids northvale-hospital-led and northvale-do-minimum: the options not taken
schemas/                       id northvale-profile: the little PHASe's core and profiles lack
tests/                         questions an executive would ask, with the answers the model must give
texts/                         the case for a board, in eight chapters; every fact is a link to a thing of the model
```

A scenario is a change set, not a copy: `northvale-home-first` imports `northvale-today` and takes away the escalation
ward, hourly home care and assessment from a hospital bed. So the two ids are the before and the after from one source.

One test is expected to fail and says so (`xfail`): the partners have not agreed who answers for four of the services.
It is a gap kept in the example on purpose.

## Where it came from

Northvale was written for Gulliver Explorer, and was brought across on 2026-12-12. What changed on the way:

- **PHASe moved on** (0.7 to 0.12): `Constraint` is now `Condition`, and an objective of the business case says
  whether it is stated as an outcome or an output (`statedAs`, which was `basis`).
- **The board paper became texts.** A fact is a link as the bench writes one, `[words](@northvale-home-first#id)`.
  The Explorer's exhibits, questions and routes, which only the Explorer drew, were left behind: the literate
  blocks in chapter 3, the paper model and its tests, and the tangled files.
- **The legend** kept its bands and the words for its links. Its colourings and its states over time were the
  Explorer's map's, and the bench's map has neither.
- **Four statements are left as they were written, and Gulliver warns of them**: the economic case's benefits and
  constraints, the financial case's costs, and what the project delivers. PHASe 0.12 no longer declares those
  properties for those classes, and one of the tests asks about the first. Nothing fails. Saying them PHASe's new
  way is a decision about the model, for whoever owns Northvale to make.
