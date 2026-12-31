# Making the repository publishable

**Status: done (2026-12-21). The repository is public, and 0.19.1 is its first release.** What is left is at the
foot of P8 (§4). The owner asked, with the hosting design ([HOSTING.md](HOSTING.md)), for "a plan to make this
desktop bench a publishable repo" on 2026-12-20; each step below says what was planned and then what was built.

## 1. What publishable means

Four things, each resting on the one before. The plan reaches all four; the owner may stop at any.

| | a stranger can | what it takes |
|---|---|---|
| **Open** | read the repository, and nothing in it or its history should not be read | a licence, and a look at what is in it |
| **Buildable** | clone it on a clean machine and build it, with the commands the README gives | no checkout beside it that the build does not fetch for itself |
| **Installable** | download the program and open it without being warned off | releases, signed for macOS and Windows |
| **Open to others' work** | report a fault, or send a change, and know the terms | the usual files, and checks that run by themselves |

Not in this plan: putting the crates on crates.io (`publish = false` stands; nothing outside depends on them),
and any of the hosting in HOSTING.md.

## 2. Where it stands

Read from the repository on 2026-12-20. Each row is something the plan answers.

### The licence, and what is linked in

| found | where |
|---|---|
| The bench has no licence: `license = "UNLICENSED"`, and no `LICENSE` file. As it stands nobody outside may use it | `Cargo.toml` |
| 574 Rust packages are locked, three of them the bench's own. Of the rest, all but 23 are under MIT, Apache-2.0, BSD or the like, which ask only that their notices are kept | `Cargo.lock` |
| **ELK is 18 of the 23**: `elk-layout` and the `org-eclipse-elk-*` crates it brings, a port of the Eclipse Layout Kernel to Rust. "EPL-2.0 OR GPL-3.0-or-later". It is what places every picture, linked unchanged through `bench-view` | DESIGN.md §13, still open |
| **Five are MPL-2.0**: `cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext`. They come with Tauri, unchanged | `cargo tree -i` |
| The page ships React and nothing else of anyone's (MIT). Its other packages build it and are not shipped | `web/package.json` |
| The icons are made here, from `icon.svg`. There is no font or picture from elsewhere | `crates/gulliver-bench/icons/` |
| Both examples are invented, and Northvale says so. Corner Clinic does not yet say so in so many words | `examples/` |

### What it needs beside it

| found | where |
|---|---|
| **Gulliver is linked from a checkout next door**: `gulliver = { path = "../../../gulliver" }`. A clone alone does not build | `crates/bench-core/Cargo.toml` |
| **PHASe is read from a checkout next door** by both examples, and so by the tests and the check | `examples/*/gulliver.yaml`, `tools/check.sh` |
| Both are public, both Apache-2.0. Gulliver is at `v0.17.3`, with built programs on its releases, and is not on crates.io. PHASe is at `v0.13.0` | GitHub |
| The two workflows fetch both at whatever their main branch holds that day, not at a version | `.github/workflows/` |
| The README, CLAUDE.md, DESIGN.md §11 and §14, and SERVING.md §3 point at two more checkouts, `../gulliver-expert` and `../gulliver-explorer`. Nothing builds from them. Whether they are public was not looked at | |

### What is in it, and in its history

| found | |
|---|---|
| 236 files, 68 commits, 28 version tags, one author. The history is 5 MB and holds no file over 150 KB | small enough to publish whole |
| The whole history was searched for eight marks of a secret: private keys; GitHub, Anthropic, AWS and Slack tokens; a password or a key given a value. **None was found.** A scanner made for the purpose has not been run | to do in P4 |
| Every commit carries the author's name and address | the owner's to look at: once public it cannot be taken back |
| `homephree` is named in eight files: the workflows, the codespace's files, a guide topic. `humphries.tech` is the examples' namespace and the program's identifier, `tech.humphries.gulliver-bench` | right if the repository stays where it is |
| `kevinh` appears twice, as the example of a person's folder | DESIGN.md §3, QUERY-VIEWS.md §5 |
| No path of this machine is in any file. The `/Users/me/…` in the guide and the start page are examples, and are a Mac's | to make plain for Windows and Linux |
| `examples/corner-clinic/changes/` is the owner's own work in the example. It is not committed, and nothing stops it being | `.gitignore` |
| CLAUDE.md says "Private repository", holds the owner's words on the code, and is written to an agent. The README is written to the owner, and one line of it is out of date | |

### How it is checked, packaged and kept safe

| found | where |
|---|---|
| **Nothing runs by itself.** Both workflows are started by hand. `tools/check.sh` is run at a desk | `.github/workflows/` |
| The workflows name the actions they use by a tag that can be moved, not by a commit. Gulliver's name a commit | |
| **What is packaged is not signed.** macOS is signed ad hoc so that it runs at all; each system warns before opening it. What is made is kept with the run for a fortnight and published nowhere | `tools/package.sh`, the guide's *Installing* |
| The window's content security policy is off (`"csp": null`), and Tauri's own functions are open to the whole page (`withGlobalTauri`) | `tauri.conf.json` |
| The repository has no branch protection, secret scanning or alerts on dependencies: on this plan GitHub gives them to public repositories only | GitHub |
| There is no `LICENSE`, `NOTICE`, `CONTRIBUTING`, `SECURITY`, code of conduct, owners file, or list of permitted licences. Gulliver has each, and PHASe a `NOTICE` and a code of conduct: they are the pattern | `../gulliver`, `../phase` |
| The codespace's image is private | GitHub's packages |

## 3. For the owner to decide first (P1)

Nothing else can be done well before these, and the first three cannot be undone once the repository is public.

1. **The licence.** **Decided, 2026-12-20: Apache-2.0, as Gulliver is.** Recommended: **Apache-2.0**, as Gulliver and PHASe are. It lets anyone use and change the
   bench, keeps the notices, and gives a licence to any patent in what is contributed.
2. **ELK.** **Decided, 2026-12-20: kept, with a notice that says it is used.** The licence's own text was read
   that day (below). Recommended: keep it, and say so. EPL-2.0 is a licence on ELK's own files: it asks that those files
   and any changes to them stay under it, and it lets a program that links them be under a licence of its own.
   The bench changes nothing in ELK. What is owed when the program is handed on built is to say that ELK is in
   it, under EPL-2.0, and where its source is. **This is the usual reading and is not advice**: the licence's
   own questions and answers on linking and on handing on a built program are to be read, or someone asked who
   advises on such things, before P2 is called done. It is owed for the image and the installers **whether or
   not the source is ever public**. The other way is another layout engine, which is a rewrite of `bench-view`.

   **What EPL-2.0's text says** (read 2026-12-20; its questions and answers page could not be read):
   - A work that only links to the program, binds to it by name or subclasses it is **not a "Modified Work"**.
     The bench does only that, so the licence does not reach the bench's own code.
   - Handing the program on in built form owes three things (its section 3): **a statement that ELK's source is
     available under EPL-2.0 and how to get it; a copy of EPL-2.0 with each copy; and no notice of ELK's removed
     or changed**.
   - So a notice alone is not quite enough: `NOTICE` says ELK is in the bench and where its source is, and the
     text of EPL-2.0 goes beside the bench's own licence, in the repository, the installers and the image.
   - Not settled by the text: that taking the EPL-2.0 side of "EPL-2.0 OR GPL-3.0-or-later" is simply a choice.
     It is the ordinary meaning of "OR" in a crate's licence. Still not advice.
3. **The history.** Publish it whole, or start the public repository from one commit. Recommended: whole. It is
   small, it is searched, and it is the record of why the bench is as it is. It hangs on the address in the
   commits: if that is not to be public, the history is rewritten first, and every tag with it.
4. **Which documents go.** Recommended: all of them, as they are. DESIGN.md, the proposal and the designs in
   `docs/` are how a stranger learns what the bench is for. CLAUDE.md stays as the notes for an agent working
   here, with what it says of the repository put right. The README is written again (P6).
5. **Where it lives and what it is called.** `homephree/gulliver-bench`, "Gulliver Bench", and the identifier
   `tech.humphries.gulliver-bench`. The identifier is where each system keeps what the window remembers, so it
   is settled before the first release and not after. Whether the name is free to use has not been looked into.
6. **Signing.** Whether to pay for it: Apple's developer membership, and a certificate or a signing service for
   Windows. Without them the bench is installable only by someone willing to be warned, and Windows 11 can
   refuse it outright. Both take days to be granted, so they are asked for early.
7. **Whose work is taken, and on what terms.** Recommended: as Gulliver, one maintainer, changes by pull
   request, each commit signed off under the Developer Certificate of Origin.

## 4. The steps

Each ends in something that can be checked. None is begun until told.

| step | what | done when |
|---|---|---|
| **P1** | **The decisions** of §3 | each is written into DESIGN.md §13 |
| **P2** | **The licence and the notices** | the program can say every licence in it, and a check fails for one not allowed |
| **P3** | **It stands alone** | a fresh clone on a clean machine builds and passes the check, by the README's commands |
| **P4** | **What is in it** | a scanner finds nothing in the history, and nothing private is in any file |
| **P5** | **Checked by itself, and looked at for safety** | every push and pull request is checked on GitHub; what the bench trusts is written down |
| **P6** | **For a stranger** | someone who has never seen it installs it and opens Corner Clinic, from the README alone |
| **P7** | **Releases** | a tag makes a release, signed where it is to be, with the image beside it |
| **P8** | **The day** | the repository is public |

### P2. The licence and the notices

**Built, 0.17.0 (2026-12-20).** `LICENSE`, `NOTICE`, `LICENSES/EPL-2.0.txt`; `license = "Apache-2.0"` in the three
manifests; the guide's topic *Licences*, written by `tools/licences.mjs` from the lock files and held by the
check; `deny.toml`, held by the check. What differs from what was planned below:

- **No command of its own.** The list is a guide topic, so `guide` is the command:
  `gulliver-bench call guide '{"topic": "licences"}'`, and **?** in the window.
- **Both licences' texts are in the topic**, so the program carries them wherever it goes: an installer, the
  image, or `cargo install`. Nothing was added to the image or the installers beside the program.
- **The list is of every package the lock file names**, which is more than is built into any one system's program.
- **Not done:** the advisories check (it reads a database from the network, and is P5's); and the image has not
  been made again, so the one on GitHub is still 0.16.2's and carries no licence.

As planned:

- `LICENSE` (the licence's text) and `NOTICE` (what the bench is, whose it is, and that ELK is in it under
  EPL-2.0 with where its source is).
- `license` in the workspace's `Cargo.toml` and in `web/package.json`.
- **A list of every licence in the program, made and not written**: from `Cargo.lock` and the page's lock file,
  by a tool made for it, into a file that is packaged with the program. The guide gains a topic that shows it,
  and `gulliver-bench licences` prints it: a feature is a command, a test and a guide topic.
- **`deny.toml`**, as Gulliver has: the licences allowed, with EPL-2.0 allowed for the ELK crates by name and
  MPL-2.0 for the five by name, so that a new dependency under either is a decision and not an accident. It also
  holds the sources allowed, and the advisories. Gulliver sets two aside with its reasons, and the bench
  inherits both.
- The image and each installer carry the same list.

### P3. It stands alone

**Built, 0.18.0 (2026-12-20).** A clone alone now builds, and no checkout beside it is needed.

- **Gulliver** is `gulliver = { git = "https://github.com/homephree/gulliver", tag = "v0.17.3" }`. A Gulliver of
  one's own goes in `.cargo/config.toml`, which is not committed (README).
- **PHASe** is a source in each example's `gulliver.yaml`, at `v0.13.0`, with `gulliver.lock` committed.
- **Settled: the bench does not fetch.** Fetching runs git and writes a lock and a cache, and DESIGN.md §8 has the
  bench with no git functions and writing in two places. So `gulliver fetch` is run by a person, once in each
  project; the README says how, with no script. Unfetched, the bench passes on Gulliver's words saying to run it.
- **A file in a fetched copy** is named `phase@v0.13.0:schemas/core/x.schema.yaml`, as Gulliver names it, and
  `read-file` takes that name. Before, it would have been a path through the cache, different on every machine.
- **The image** carries Gulliver's program, built by the workflow at the tag the bench is built against, and the
  repository's own codespace runs `gulliver fetch` when it is made.
- **Not done:** the image has not been made again, so **the image on GitHub is 0.16.2's, has no `gulliver` in
  it, and a new codespace on this repository will fail until the workflow is run**. Neither workflow has been run
  since the change. `new-project` does not write `sources:`. The pointers to `../gulliver-expert` and
  `../gulliver-explorer` in the documents are P4's.

As planned:

- **Gulliver need not be next door, and need not be on crates.io.** Cargo fetches a dependency from a git
  repository at a tag as readily as from crates.io, and Gulliver is public. crates.io is the other way: the name
  `gulliver` looked free on 2026-12-20, and its dependencies are all there already. Against it: what is
  published there can never be removed, Gulliver's functions become something strangers build on, and it is
  Gulliver's repository's to do, with the owner's own crates.io account. Recommended: by tag now; crates.io
  when Gulliver wants it for itself.
- **Gulliver by its version**: `gulliver = { git = "https://github.com/homephree/gulliver", tag = "v0.17.3" }`.
  Moving to a new Gulliver becomes a line changed on purpose, and the bench no longer fails to build because the
  checkout next door is half-way through a change (CLAUDE.md). Someone working on both points the bench at their
  checkout with a `[patch]` in a Cargo settings file of their own, which is not committed.
- **PHASe by Gulliver's own sources** (decided 2026-12-20). Gulliver's library file can name a repository at a
  version (`phase: {github: homephree/phase, version: v0.13.0}`), which `gulliver fetch` copies into a cache
  outside every project and `gulliver.lock` holds to a commit (Gulliver 0.16.2 on; `gulliver doc library`). Each
  example's `gulliver.yaml` names PHASe so, in place of `../../../phase`. Nothing of PHASe is copied in.
  Fetching is a command of the `gulliver` program; a person runs it first (settled above).
- **Gulliver's own program**, which the check runs on the examples, is fetched from Gulliver's release of the
  same version.
- `tools/check.sh` and the README say all of this in one command to run first.
- The other two checkouts are named as what they are, earlier programs of the owner's, and nothing reads as
  though a stranger needs them.

### P4. What is in it

**Built, 0.18.1 (2026-12-20), but for the address in the commits, which waits on the owner (§3, 3).**

- **The scanner's report.** gitleaks 8.30.1, with its own rules, over every commit on 2026-12-20
  (`gitleaks git --redact .`): **72 commits, about 2.8 MB, no leaks found.** Over the folder as it stood
  (`gitleaks dir`), four findings, all one rule (`generic-api-key`) in one package's build output under `target/`
  (`libmuda-*.rmeta`), which is not in the repository. Nothing was found in any file that is.
- **The address in the commits: not done.** All 72 commits carry one address, at the owner's own domain. Whether
  the history is published whole, and so with that address, is the owner's to say. Nothing was rewritten.
- `.gitignore` has `examples/*/changes/`. No file that was tracked is under it.
- `kevinh` is `ann` in DESIGN.md §3 and QUERY-VIEWS.md §5. It remains in this document, which says where it was.
- Corner Clinic has a README, which says it is invented and what to do before opening it.
- CLAUDE.md no longer says the repository is private. The README never did.
- **Example paths.** The start page's two hints no longer give a path of any system; the message for a path not
  given in full gives one of the system the program was built for; the guide's *Opening a project* gives Linux's,
  a Mac's and Windows'. **The Windows forms are from general knowledge: nothing was run on Windows.**

As planned:

- **A secret scanner over the whole history** (gitleaks, or the like), and its report kept. Today's search found
  nothing, and was eight patterns.
- **The address in the commits**, as decided in P1.
- `.gitignore` gains `examples/*/changes/`, so that a person trying an example does not commit their own work.
- `kevinh` in the two examples of a folder becomes a name that is nobody's.
- Corner Clinic says it is invented, as Northvale does.
- CLAUDE.md and the README no longer say the repository is private.
- The guide's and the start page's example paths are right for the system they are shown on.

### P5. Checked by itself, and looked at for safety

**Built, 0.19.0 (2026-12-20), but for what only a public repository has.**

- **Found and closed: a served bench acted on a call from a page of another site.** Any page open in the person's
  browser could send `POST /call/<command>` to `127.0.0.1:8796`: the `Host` was this machine's, so it was
  answered, and a call writes files and can run `ask`. The browser kept the answer from that page, but the bench
  had acted. A call is now refused unless the browser says it is from the bench's own page (`Sec-Fetch-Site`, or
  for an older browser an `Origin` that is the `Host`), or nothing says it is from a page at all. Tested in
  `serve.rs`. **Not seen in a codespace**, where the page is at GitHub's address: the test covers what a browser
  sends there, and whether GitHub's forwarding passes `Sec-Fetch-Site` on unchanged was not tried.
- **The window has a content security policy**, in place of `null`. Seen in the window: the page draws and
  answers, and a script made from text and a picture from another site are refused. `withGlobalTauri` stays: the
  page calls the program through it. The served page is given no policy yet.
- **Advisories.** `deny.toml` has `[advisories]`; five were found. Three, in `serde_json`, are closed by moving it
  to 1.0.157. Two, in `quick-xml` 0.37 (time and memory spent on hostile XML), come with Gulliver's `oxigraph`
  and have no fix in 0.37: they are set aside in `deny.toml` with the reason, and are **Gulliver's to move**. The
  advisories are not in `tools/check.sh`, which uses no network; `cargo deny check advisories` runs them.
- **`.github/workflows/check.yml`**: `tools/check.sh` on Linux, a build on macOS and Windows, on a push to main
  and a pull request. **Its jobs are skipped while the repository is private**, and it can be run by hand.
  **It has never been run.** `advisories.yml` is run by hand; its weekly run is commented out until P8.
- **Every action is named by its commit**, in all four workflows, at the versions they used before. Each
  workflow reads the repository and no more, but for the image's, which writes the package. None uses a secret
  but the image's own token, and none runs on `pull_request_target`.
- **`.github/dependabot.yml`**: Rust, the page and the actions, weekly. **GitHub will begin to open pull requests
  from this**, private or not.
- **`SECURITY.md`** says what the bench trusts, and what is known and not closed: `reveal` is not held inside the
  project, the library may name files outside it, and `serve` has no sign-in.
- **Not done, and P8's:** the main branch protected (it would stop the pushes this work is made by), reports
  taken in private, secret scanning, and alerts. The other three systems' builds have not been run.

As planned:

**Checks.** Once public, GitHub's ordinary machines cost nothing for it, so what is run by hand to save the
owner's minutes can run on every push.

- A workflow on every push and pull request: `tools/check.sh` on Linux, and a build on macOS and Windows.
- The licence check of P2, and a check of advisories each week.
- Every action named by its commit; each workflow given only the permissions it uses; nothing that hands a
  secret to a change from a fork.
- Updates to dependencies proposed by GitHub, for Rust, the page and the workflows.
- The main branch protected: a change goes in by pull request with the checks passed.

**Safety.** A look at what the bench trusts, written down as `SECURITY.md`'s scope, before strangers are invited
to look for themselves:

| what | the question |
|---|---|
| A project someone hands you | what can a hostile `bench.yaml`, model, legend or Markdown file make the bench do? Writing by path is held in `files::Place::of`, and a document's HTML is made with nothing a person wrote run. Both are to be tried on purpose |
| The window | a content security policy as a second fence, in place of `null`; whether the whole page needs Tauri's functions |
| `serve` | this machine only, and a `Host` that is not this machine is refused. To add: a test that a `POST` from a page of another site is refused |
| `ask` | it runs a program found on the path, or named in the environment |
| The commands that reach the machine | `open`, `survey`, `new-project`, `reveal`: what each can be made to touch |

Then on GitHub: reports of a vulnerability taken in private, secret scanning with pushes checked, and alerts on
dependencies. All three come with a public repository.

### P6. For a stranger

**Built, 2026-12-20, with no change to the program, but for the guide's *Installing* topic.**

- **The README is written again**: what the bench is, a picture, installing, the first five minutes on Corner
  Clinic, building, then the design. The five minutes were followed in a browser on the served page: the names of
  what is clicked are the page's own. The picture is a view the bench draws (`docs/pictures/`), not the window.
- **It says there is no release to download**, which is so until P7's workflow has run on a public repository.
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (as PHASe's), `.github/CODEOWNERS`, forms for a fault and a request, and
  a checklist for a pull request.
- **Not done: the guide's *Installing* topic for a program that is signed.** Nothing is signed, and whether to
  pay for it is the owner's (§3, 6). The topic still says what each system asks of a program that is not.
- The forms and the owners file do nothing until the repository has issues from other people, which is P8.

As planned:

- **The README, written again**: what the bench is in three sentences, a picture of it, how to install it, the
  first five minutes on Corner Clinic, then how to build it. What it says of the design moves below that.
- `CONTRIBUTING.md`: how to build and check; the rules a change is held to, from CLAUDE.md (a feature is a
  command, a test and a guide topic; the page holds no rules; how the code is written); signing off.
- `SECURITY.md`, from P5. A code of conduct, as PHASe has. An owners file. Forms for a fault and for a request.
- The guide's *Installing* topic, for a program that is signed.
- `CHANGELOG.md` stays as it is: it is already written for a reader.

### P7. Releases

**Built, 2026-12-20: the workflow, which has never been run.** No change to the program.

- **`.github/workflows/release.yml`.** A tag `vX.Y.Z` pushed: the tag is checked against the version and the
  change log; the program is packaged on the three systems; a release is **drafted**, for the owner to look at and
  publish, with what each system made, `LICENSE`, `NOTICE`, EPL-2.0's text, `SHA256SUMS`, and that version's part
  of the change log as its notes. Only the last job may write, and only the release.
- **Its jobs are skipped while the repository is private**, as the check's are: a tag is pushed with every
  version, and packaging on three systems would spend the owner's minutes each time. It can be run by hand on a
  tag. **It has not been run, so nothing in it is proven**: not the packaging from the top of the repository, not
  the draft. The change log's part for a version was tried here and comes out right.
- **Not signed.** The owner has not said whether to pay for it (§3, 6). The workflow has no signing steps and
  uses no secret but its own token.
- **The image is not part of it.** It is still made by its own workflow, by hand, and is still private and
  0.16.2's. Making it public is the owner's, on the day (P8).
- **No updater**, as planned. The guide does not yet say where the next version is: there is no public place to
  point at until P8.
- The Package workflow stays, for trying the packaging without a release.

As planned:

- **A tag makes a release.** `vX.Y.Z` pushed: the tag is checked against the version, as Gulliver's is; the
  program is packaged on the three systems; the release holds what each made, with a checksum for each.
- **Signed**, if P1 says so: macOS with a Developer ID and Apple's notarisation; Windows with a certificate or a
  signing service. Their secrets are the repository's, given to the release workflow alone. Linux's packages are
  not signed, and their checksums are given.
- **The image**, made public and pushed with the same version, so that a codespace on any repository can use it
  (HOSTING.md §5).
- **Not at first: the program updating itself.** Tauri's updater signs with a key of its own, and if that key
  is lost nobody who has the program can be sent another. The program says its version, and the guide says where
  the next is.
- Later, and only if asked for: Homebrew, winget, a package repository for Linux.

### P8. The day

In this order, on one day:

1. The scanner once more, on what is about to be public.
2. The repository's description, its topics and its address for the guide.
3. **Public.** Then at once: branch protection, private reports, secret scanning, alerts.
4. The image's package made public.
5. The first public release, from a tag.
6. Issues open; who answers them, and how soon, said in the README as Gulliver says it.

**What cannot be undone after step 3**: the history, with every address and every word in it; and the licence
on what was published under it.

**Done on 21 December 2026, at 0.19.0 and then 0.19.1, on the owner's word, but for what is listed last.** The
owner chose: the whole history; the workflows first run once public; the first release drafted and looked at
before it was published, since the program is not signed.

- Step 1: gitleaks over all 77 commits found nothing.
- Step 2: the description was already there; eight topics were added. No address for the guide: there is none.
- Step 3: **the repository is public**, with its whole history. Then: reports taken in private, alerts and
  GitHub's proposed fixes, secret scanning with its check on pushes, and three rule sets. `main` cannot be
  deleted or have its history rewritten, by anyone; a `v*` tag cannot be deleted, moved or rewritten. A change
  to `main` needs a pull request approved by an owner of the code, except from the repository's own
  administrator, whose pushes this work is made by. A pull request is not held until *Check* passes: its result
  is shown, and the owner decides. Not tried with a push from anyone else, since there is nobody else yet.
- Who can change it: the owner alone. Anyone may fork it and open a pull request. Someone invited as a
  collaborator may write to it, all of it, since a person's account has no finer roles than that; they are
  held to the pull request. Claude is listed by GitHub as a contributor because each commit names it as a
  co-author. That is a credit and gives no access; the owner has said to leave it.
- The weekly check of advisories is switched on.
- *Check* ran for the first time on the push after going public. Windows built. Linux failed on one test, which
  asked for a checkout of PHASe beside the repository; it now takes PHASe from the fetched library.
- Step 4, in part: the image workflow was run and made the image at 0.19.0.
- 0.19.1: Dependabot's eleven proposals were made by hand in one change and checked here; the guide's
  *Installing the program* says where each version is. Its tag starts *Release*: `v0.19.0` could not, since that
  tag was made before the release workflow was.
- At 0.19.1 *Check* passed on all three systems, and *Release* drafted the first release: a `.dmg`, an
  installer for Windows, a `.deb` and an `.rpm`, the licences and `SHA256SUMS`. Dependabot closed its eleven
  proposals itself. None of the packages has been installed and opened by anyone.
- Step 5: the owner had the draft published. **0.19.1 is the first public release.**
- No codespace was left to take down. The image is kept, since a codespace is made from it.
- **Not done:** the image's package made public, which is the owner's, in the package's settings; and the image
  is 0.19.0's, not 0.19.1's. Step 6: issues are open, but the README does not yet say who answers them or how
  soon, which is the owner's to promise. Nothing is signed.
- **31 December 2026, on the owner's word: Dependabot's small updates merge themselves.** The approval `main`
  asks for need no longer come from an owner of the code: any approval counts, and only the owner can give one
  today. GitHub's workflows may approve a pull request. `.github/workflows/dependabot-merge.yml` waits for
  *Check* on Dependabot's minor-and-patch groups (Rust, the page), and approves and merges by rebase only if
  every job passed on the commit the pull request points at. Updates to the actions, and any update proposed
  alone, still wait for the owner. Gulliver does the same with its own workflow.

## 5. The order, and what each waits on

```
P1 decisions ─▶ P2 licence ─▶ P3 stands alone ─▶ P4 what is in it ─▶ P5 checks, safety ─▶ P6 for a stranger ─┐
      │                                                                                                    ▼
      └─▶ signing asked for (days to be granted) ───────────────────────────▶ P7 releases ───────────▶ P8 the day
```

- **P2 to P4 are small**: files, settings, one script and one new command.
- **P5 and P6 are the work**: a workflow that passes on three systems, the look at safety, and a README a
  stranger can follow.
- **P7 waits on other people**: Apple and a certificate issuer. It is asked for at P1 so that it is ready by P8.
- **P3 is worth doing even if nothing is published.** It ends the bench failing to build when Gulliver's
  checkout is mid-change.

## 6. What publishing changes for hosting

- **A public image** is what lets a codespace on someone else's repository run the bench (SERVING.md §14, "What
  has to be public"). Until then only this repository's codespaces can.
- **ELK's notice is owed for that image today**, since the image is the built program handed on. It is private,
  so it has been handed to nobody yet.
- Every host in HOSTING.md fetches the same image; none needs the source public.

## 7. Not known

- Whether the reading of EPL-2.0 in §3 holds for a port of ELK and a program that links it. To be confirmed
  before P2 is done.
- Whether "Gulliver Bench" is free to use as a name.
- Whether the two earlier repositories the documents name are public, and whether they should be.
- What a scanner made for the purpose finds in the history.
- Whether the check passes on Windows and on Linux. It has only been run on a Mac; the package workflow builds
  on all three and runs no tests.
- What Apple's and a Windows issuer's terms ask of a program with one author.
