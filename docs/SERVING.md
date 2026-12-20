# The later phase: a served bench

**Status: a design, not built (2026-12-12), and turned on 2026-12-19.** Nothing here is started until the owner
says. The owner has since decided that a project is worked on as a git repository and that people sign in with
their git account. **§13 says what that changes and is the current design**; §4 to §12 stand only where §13 says so.
On 2026-12-20 the owner decided the bench stays a desktop program for now: [HOSTING.md](HOSTING.md) sets the hosts
side by side, for one person and for many, and says where it differs from this file.

DESIGN.md §8 ends: "Later: serving and sign-in. The same command table answered over HTTP behind a proxy, the person
taken from the sign-in, and `changes/<person>/` kept on the server." This is that phase worked up. It takes what
the Explorer decided for its server (`../gulliver-explorer/docs/SERVER.md`, `crates/explorer-server`) wherever that
fits, and says where the bench differs.

## 1. What is asked for

The owner, 2026-12-12: the server works with a login, keeps a person signed in with a cookie, and serves more than
one project. Change notification is in doubt, "since we can see what is happening on the files".

So: several people, each in a browser, each signed in as themselves, each choosing among the projects they may
open, each working in their own `changes/<person>/` on the server, sharing and adopting as at the desk.

## 2. What is there already

| needed | where it stands |
|---|---|
| The person is an argument of every command | Rule 2 of DESIGN.md §8. `Bench::call(person, command, arguments)`; no command finds out who is asking |
| The command table over HTTP | `gulliver-bench serve`: `POST /call/{name}`, `POST /parts/{name}`, and the page's files |
| Each person's work apart | `changes/<person>/`; the loaded libraries are kept by person and variant (`Desk.variants`) |
| Calls taken one at a time | One thread owns a project; a call is a message to it. Two people cannot interleave a write |
| A page that follows the files | The page asks `stamp` every few seconds and reads again when it moves |
| Commands that reach beyond the project are marked | `Reach::Machine`: `open`, `survey`, `new-project`, `reveal`, `ask`, `asked` |

What `serve` is not: it listens on the loopback address only, refuses a `Host` that is not this machine, answers
every request as the one person the program was started for, and holds one project.

## 3. What the Explorer decided, and what is taken

| the Explorer decided | here |
|---|---|
| **A session is a random 256-bit token in a cookie** scripts cannot read: `HttpOnly`, `SameSite=Lax`, `Secure` when reached over https. The server keeps a hash of the token, so a copy of its records signs nobody in | Taken as it is |
| **Sessions outlast a restart**, kept in SQLite through sqlx; nothing else is in the database, and the model never is | Taken. The file is in the server's own folder, not in any project |
| **Two ways to sign in.** Single sign-on by OpenID Connect (authorisation code with PKCE, state and nonce; the `openidconnect` crate), which a deployment uses. Local accounts with Argon2 hashes, for development and tests | Taken |
| **The provider says who someone is; the server decides who may come in**: only people listed in its configuration, only with a verified address | Taken. The list also gives each person the name of their folder |
| **The server refuses to start with local accounts unless it listens on this machine only** | Taken |
| **Five wrong tries lock an address for a minute** | Taken |
| **Secrets come from the environment**, named in the configuration, never written in it | Taken |
| **One YAML configuration file; an unknown setting is an error** | Taken |
| **Every answer carries a content security policy** allowing only the server's own scripts and forbidding framing | Taken |
| **A failure is JSON with a message and the status that says why** | The bench has this already (`Refusal`, `status_of`) |
| **The page asks every few seconds whether anything changed.** No push | Taken: it is what the bench does too (§7) |
| **Roles: reader and member; nobody changes anything** | Differs: here people change things, so roles say who may (§6) |
| **One project for each deployment** (its architecture leaves "many teams in one" open) | Differs: many projects, as asked (§5) |
| **Assistants call the Anthropic API with a key the server holds** | Not taken yet: the bench keeps no key (§9) |
| **The server reads a workspace and never writes** | Differs: the bench writes, in its two places, as now |

The Explorer's code is a source to read, not to copy as it stands: it is written to other rules than the bench's
(CLAUDE.md), so `auth.rs`, `sso.rs`, `store.rs` and `config.rs` are written again here, with its
tests carried over.

## 4. The server

The one program, started another way (decided 2026-12-12, §10): the same `bench-core`, the same page, the same
command table, and no window opened.

```
gulliver-bench serve --config bench-server.yaml   the server: many people, many projects
gulliver-bench serve bench.yaml                  as now: one person, one project, this machine, no sign-in
gulliver-bench hash-password                     a local account's password, from standard input
gulliver-bench serve --config ... --check        reads the configuration and every project it names, and says what is wrong
```

```yaml
# bench-server.yaml. Paths are relative to it.
listen: 127.0.0.1:8790                # the proxy in front speaks https to the world
public_url: https://bench.example.org # what people type; https, or http for localhost
state: state                          # the server's own folder: sessions, and nothing of any project
session_hours: 12

sign_in:
  single_sign_on:
    issuer: https://login.example.org
    client_id: gulliver-bench
    client_secret_env: BENCH_CLIENT_SECRET
  local: []                           # development and tests; refused unless listening on this machine only

people:                               # who may come in at all
  - name: kay                         # the folder under changes/, by the rule in project::person
    email: kay@example.org

projects:
  - name: corner-clinic               # what the address says
    file: /srv/projects/corner-clinic/bench.yaml
    roles: { kay: steward, ann: author, lee: reader }
```

- **It listens behind a proxy** that ends https. `Secure` is set on the cookie when `public_url` is https.
- **The `Host` check stays, turned round**: a request is answered only if its `Host` is `public_url`'s. A `POST`
  must also carry an `Origin` that is `public_url`. With `SameSite=Lax` that is two closed doors against a page
  from another site.
- **`gulliver-bench serve` with a project file stays as it is**: one person, one project, this machine, no
  sign-in. It is for development, and for a person who wants the page in a browser.
- **Both use one router.** The handlers of `serve.rs` are the same for both; given a configuration, the server adds the
  session and the project in front. So a command cannot be answered one way by the window and another by the
  server (rule 1).

## 5. More than one project

- **A project is named in the configuration and nowhere else.** The address carries the name; the server looks the
  name up. No request names a path, so nobody reaches a folder the configuration did not give.
- **One bench for each project**, each with its own thread, opened the first time someone asks for it and let go
  when nobody has for a while. A slow view in one project holds nobody up in another.
- **`open`, `survey`, `new-project` and `reveal` are not answered by the server**: they reach across the
  computer, which is right at a desk and wrong here. They are left out as `mcp` leaves them out, and `commands`
  does not list them, so the page, which holds no rules, does not offer them. A project is added to a server by
  whoever keeps its configuration.
- **What a person sees first** is the projects they have a role in, each with its title and `about`. One project
  only, and they go straight in.

| address | answer |
|---|---|
| `GET /api/sign-in` | how this server signs people in |
| `POST /api/session` · `GET /api/session` · `DELETE /api/session` | sign in with a local account · who is signed in · sign out |
| `GET /auth/start` · `GET /auth/callback` | single sign-on: to the provider and back |
| `GET /api/projects` | the projects this person may open, and their role in each |
| `POST /p/{project}/call/{name}` | a command, for the signed-in person, in that project |
| `POST /p/{project}/parts/{name}` | the same, answered in parts |
| `GET` of anything else | the page |

The page's files need no session; they hold no project's data. Everything else but sign-in answers 401 without one.

## 6. Who may do what

The person in a call is **the name the configuration gives the signed-in address**, and nothing a request says. That
name is their folder, so it is checked once, when the configuration is read.

Three roles, given for each project:

| role | may |
|---|---|
| **reader** | read common and every shared variant, look at any view, filter, read texts. Writes nothing |
| **author** | also make variants and changes of their own, keep views and texts, share, compact |
| **steward** | also adopt a variant into common |

- **Each command says the least role it needs**, in the command table, as each says its `Reach` today. The server
  asks the table before it calls the bench. A test fails for a command with no answer, so a new command cannot
  slip in open to everyone.
- **The page is told the person's role** with the project, and draws what they may do. It still holds no rule: a
  reader who asks for `change` anyway is refused by the server.
- A person with no role in a project is told there is no such project (404), not that it is closed to them.

At the desk nothing changes: the window and `call` ask as a steward of whatever is opened.

## 7. Seeing what others do

No push, no socket. The owner's doubt is borne out by what is there:

- **A page already asks `stamp` every few seconds** and reads again when it moves. That works the same over a
  network; it is how the Explorer's page stays live too.
- **The stamp is of the files**, so it moves whoever changed them: another person sharing, a steward adopting, or
  someone mending a file by hand on the server.
- **What a person sees of others is what was shared or adopted**, never another's own changes. That is the design
  (DESIGN.md §4.5), and no notification should breach it.

What it costs: each open page asks every few seconds, and each ask has Gulliver look at the library's files. The
Explorer measured 2 to 3 ms for that on about 320 elements. Ten people is nothing; a hundred on a large library is
to be measured before it is promised.

## 8. What changes in the bench itself

Little, which is what rules 1 to 3 were for.

1. **A role on each command** (§6), beside `Reach`.
2. **The router shared** between `serve` and the server (§4).
3. **The page learns where it is.** Three things it does today assume a desk: it opens with the last project or a
   file chooser, it calls `/call/...` at the root, and it never asks who the person is. Served, it asks
   `/api/session` and `/api/projects`, and calls under `/p/{project}/`. A sign-in screen is new.
4. **Loaded libraries are let go.** `Desk.variants` keeps one for each person and variant looked at, for as long as
   the program runs. At a desk that is one person; on a server it grows, so one not asked for in a while is dropped
   and loaded again when wanted.
5. **Nothing in `bench-core` learns about HTTP, cookies or sessions.**

## 9. Left out of this phase

- **Ask in a served page.** `ask` runs the Claude Code of whoever started the program, and is `Reach::Machine`, so
  the server does not answer it. Giving it back means the server holding a key, as the Explorer's does
  (`assistant.api_key_env`), which the bench has so far refused to do. A decision of its own, later.
- **An agent's way in over the network.** `mcp` speaks to a program on the same machine. An agent working for a
  signed-in person from elsewhere needs a token and MCP over HTTP.
- **Git.** As now, the bench runs none (rule 6 of DESIGN.md §8; and decision 4 below).
- **Postgres.** SQLite holds sessions; the Explorer's note stands that only the store changes if a deployment has
  a database server.

## 10. For the owner to decide

1. **One program or two.** Decision 9 of DESIGN.md is "One program". A second, `gulliver-bench-server`, was
   recommended, so that a server with no screen need not carry the window's libraries.

   **Decided, 2026-12-12: one program.** The server is `gulliver-bench serve --config`. Decision 9 stands. What
   it costs is that the machine it runs on has the window's libraries installed, though no window opens (§11).
2. **The roles.** Reader, author, steward, with compacting open to an author. Or compacting kept for a steward; or
   two roles only.
3. **Whether a reader may keep a view.** As drawn, a reader writes nothing, so a filter of theirs is gone when they
   leave. Letting a reader keep views means a reader has a folder.
4. **How a project's folder on the server meets its repository.** People's changes, shared variants and adopted
   work are files on the server. The bench runs no git, so something else carries them to the repository and back:
   a person who keeps the server, or a job. This is the largest thing the design does not settle, and it decides
   whether someone can work on one project at a desk and on the server both.
5. **Single sign-on against what.** The Explorer's has only met a stand-in provider. Which provider this meets
   first decides what is tried for real.
6. **Ask on the server** (§9): never, or with a key the server holds.

## 11. What is not known yet

- **Whether the stamp moves for a person when another shares** into a variant they are looking at. It should, being
  of the files. To be tried first in S1 with two people.
- **How long one person's slow view holds up the rest** of a project, since one thread owns it. Measured at a desk:
  Northvale's largest views take about 0.2 s. To be measured with several pages open.
- **What the stamp costs with many pages open** on a large library (§7).
- **Whether the one program starts on a machine with no screen.** On Linux it is linked to the window's libraries
  (WebKitGTK), so they must be installed there; whether `serve` then runs with no display at all is to be tried
  first in S1, in a container. The page is the one compiled in, as `serve` has it now.

## 12. Order of building

Each step is usable and tested alone. A step is a command or address, a test and a guide topic, as always.

| step | what | done when |
|---|---|---|
| **S1** | **`serve --config` and many projects.** The configuration, the shared router, `/api/projects` and `/p/{project}/`, the page's project list. This machine only; the person is the one account in the configuration | Two projects are opened in one browser, and a change in one is not seen in the other |
| **S2** | **Sign-in and the cookie.** Local accounts, sessions kept in `state`, sign in and out, the lock on wrong tries, the `Host` and `Origin` checks, the content security policy. The person in every call comes from the session | Two people in two browsers each see only their own changes, and each other's once shared; a session outlasts a restart; a request with no session gets 401 |
| **S3** | **Roles.** Each command's least role in the table; the page drawn for the role | A reader is refused every command that writes; only a steward adopts; a test fails for a command with no role |
| **S4** | **Single sign-on, and out onto a network.** OpenID Connect, `public_url`, behind a proxy. Listening beyond this machine is refused without it | The Explorer's stand-in provider tests pass here: the forged, expired, replayed and misdirected sign-in are refused; then one real provider |
| **S5** | **Letting go and measuring.** Idle libraries and projects dropped; the measurements of §11; how to run it, in the guide | The numbers are written here, and a server left running a day holds no more than it did at the start |

## 13. Turned to git (2026-12-19)

### What the owner decided

1. **A project is a git repository, and that is where the work lives.** People push and pull "as if it were code
   (which it is)". Files change between commits, and are read from a local disk, so reading is quick.
2. **People sign in with their git account.** Assumed here to be GitHub.

This settles decision 4 of §10, the largest thing the design left open. It also means a person can work at a desk
and in the cloud both, since each is a clone.

### What follows

- **Each person works on a clone of their own.** Not one folder on a server that everyone writes in. So §5's "one
  bench for each project" becomes one for each person and project, and the worry in §11 about one person's slow
  view holding up the rest goes.
- **Sharing is a push; seeing others is a pull.** A person's own changes are already their own folder, so they
  merge cleanly. Two people who share into, compact or adopt the same thing meet as two people editing the same
  code do: the second pulls first.
- **The git host is the list of who may do what.** Read is a reader, write is an author. The `people` and `roles`
  of §4 and most of §6 go, and so do local passwords and OpenID Connect (§3, S2, S4). A steward is whoever the
  host lets write to the branch common is on; a protected branch and a pull request, if the owner wants Adopt
  reviewed.
- **The cloud disk can be thrown away**, since what matters is pushed. No network disk is needed.
- **Rule 6 of DESIGN.md §8, "No git", is in question**, and is the owner's to change. Way A below needs no git in
  the program at all. Way B needs the program to clone, and probably to commit and push for safe keeping.

### Two ways to host it

**A. A machine for each person, minted by the git host.** GitHub Codespaces makes a cloud machine from a
repository for the person who asks, signed in as them, with the repository cloned on its own disk and git already
set up as them. The bench runs there as it runs at a desk:

```
gulliver-bench serve bench.yaml --as $GITHUB_USER
```

and Codespaces passes the page to that person's browser, behind their GitHub sign-in. What is needed:

| needed | where it stands |
|---|---|
| A Linux build of the one program | The `Package` workflow builds on `ubuntu-22.04`. Not tried on a machine with no screen (§11) |
| A `.devcontainer` in the project's repository that fetches the program and the window's libraries, starts `serve`, and opens the page | To write. It is configuration, in the project, not in the bench |
| What the project's library reads, such as PHASe beside it | The container fetches it; a private one needs the codespace given leave to read it |
| `serve` answering through the host's forwarding | Not known: `serve` refuses a `Host` that is not this machine, and whether the forwarded request names this machine is to be tried |
| Push and pull | The person's, in the codespace's own source control or terminal, as for code |

No sign-in, session, role, project list or clone is written by us: the host does each. What it is not: one
address everyone goes to. A person opens a codespace, which takes a minute, and it stops when idle; work not yet
pushed stays on its disk until the codespace is deleted. It is billed by the hour for each person. And a person
sees GitHub's editor around the bench unless the page is opened on its own.

**B. One address for everyone.** The one program as `serve --config` (§4), with what §13 changes:

| part | design |
|---|---|
| Sign-in | GitHub's OAuth. The session cookie is as §3. The server keeps the person's token for as long as the session, to clone, pull and push as them |
| Projects | The configuration names repositories. A person sees those the host lets them read |
| Clones | One for each person and project, on the instance's own disk, made at first use |
| Roles | Asked of the host: read, write. Each command's least role stays in the command table (§6) |
| Keeping work safe | The disk is not kept, so the server commits each writing command and pushes it to a branch of the person's own. Sharing to everyone stays the person's push |
| Seeing others | A pull when the person asks, and one every so often; the page then sees the files change (§7) |

On **Elastic Beanstalk**: the Docker platform, so the image carries the window's libraries; one instance, with
scaling held at one and deploys all at once; a load balancer in front for https with AWS's certificate; the
OAuth secret from the environment; the instance's own disk for clones and sessions. An instance replaced loses
sessions (people sign in again, one press) and nothing pushed.

Steps for B, in place of S1 to S5: **G1** per-person clones and many projects, with a token from the
configuration; **G2** GitHub sign-in and the cookie; **G3** roles from the host; **G4** commit, push for safe
keeping, and pull; **G5** the container and Beanstalk. G2 and G4 are the large ones.

### Simpler machines than Beanstalk, for B

Once nothing on the disk has to be kept, B is one container that needs https and a secret. Beanstalk's scaling and
rolling deploys are not used. Simpler: a single virtual machine at a fixed price (AWS Lightsail, or one EC2
instance) with a small proxy that fetches its own certificate; or a service that runs one container and gives it
https (AWS App Runner, or the like elsewhere). None has been tried here.

### Recommended

**A first.** It needs no server written, it is what the owner described (a machine for each person, backed by
their git account), and nothing in it is thrown away if B follows: the repository's layout, the Linux build and
pushing and pulling are the same. It also shows, with real people, whether working by push and pull suits them,
before G1 to G5 are spent. B is for when people must not be asked to open a codespace.

### For the owner to decide

1. **A, B, or A then B.**
2. **Whether the program runs git** (rule 6). Not needed for A.
3. **Whether Adopt goes through a pull request**, or a steward pushes to common's branch.
4. **Whether a person's unshared changes are pushed where every reader of the repository sees them.** They are in
   the project's folder already; this puts them on the host.

### Not known

- Whether `serve` starts on a Linux machine with no screen, and answers through a codespace's forwarding.
- Whether the `Package` workflow's Linux build is whole: it has not been run since 0.16.0, and running it spends
  the owner's minutes.
- What a codespace costs for the people there would be, and how long one takes to open with the program fetched.

## 14. Way A as built (0.16.1, 2026-12-19)

The owner chose A: a codespace for each person, and the program at a desk as it is. What is there:

| what | where |
|---|---|
| The machine a codespace runs on: Ubuntu 22.04, the program from its `.deb`, the window's libraries | `codespace/Dockerfile` |
| What starts the page there, for the codespace's GitHub account, each time it starts | `codespace/start.sh`, in the image as `gulliver-bench-in-a-codespace` |
| The configuration a project copies | `codespace/devcontainer.json` |
| The same for this repository, on Corner Clinic, with PHASe fetched beside it | `.devcontainer/devcontainer.json` |
| The workflow that builds the program for Linux, starts it with no screen, and pushes the image to this repository's packages | `.github/workflows/codespace.yml`, run by hand |
| The guide topic | *In a codespace* |
| A test that holds the port, the script's name and the configurations together | `program.rs` |

**The program is not changed.** It runs no git (rule 6 stands), `serve` is as it was, and the person is given to
it by `--as`. Left alone it would take the machine's name, which is the same in every codespace, so every person's
changes would land in one folder; the start script exists to prevent that.

**Tried here, on a Mac**: the start script, with a stand-in for `setsid`: it refuses with no GitHub name or no
project file, and the page it starts answers as the GitHub name given. A request shaped as a codespace is
reported to forward one (`Host: localhost`, an `Origin` and `X-Forwarded-Host` of `app.github.dev`) is answered.

**The workflow was run on 2026-12-19** (run 50468482576, 13 minutes, all steps passed). It showed that **the
program starts on Linux with no screen**: installed from its `.deb` on Ubuntu 22.04, with no display set, it served
the page and answered `project` for Corner Clinic. And it pushed the image, as `0.16.1` and `latest`. The image's
visibility was not read from here; a new package is private.

**Not tried**: a codespace. Whether the page arrives in a person's browser, and as whom, is not shown until one is
opened.

### What has to be public, and what does not

| thing | today | for a person outside to use a codespace |
|---|---|---|
| The project's repository | the project's own | **Stays private.** A person needs to be let into it, and that is the whole of sign-in |
| The image with the program in it | not built; a package of this repository is private at first | **Public, or the project's repository named in the image's settings.** Naming repositories is expected to work only for repositories of the same owner as the image; for a company's own organisation the image is public, or copied into the company's registry |
| This repository, the program's source | private | **Stays private.** The image carries the built program, not the source |
| Gulliver | public | Nothing to do. Its repository has no licence file; `Cargo.toml` says Apache-2.0 |
| PHASe | public | Nothing to do, for a project that reads it. Its repository has no licence file |
| A project's other libraries | the project's own | Fetched when the codespace is made; a private one needs the codespace given leave to read it |

A public image is the program handed to anyone. Two things are owed before that: **ELK's licence** (EPL-2.0,
DESIGN.md §13, "to be decided before anything is handed to anyone outside"), and a licence for the bench itself,
which says `UNLICENSED`.

### In a company

- **Whether codespaces are allowed is the company's setting.** An organisation turns them on for its repositories
  and chooses who pays. Accounts a company manages itself cannot use a personal allowance: the organisation pays.
- **Where the project's repository lives decides the rest.** In the company's organisation, the image has to be
  one that organisation's codespaces can fetch.

### Next, in order

1. ~~Run the **Codespace image** workflow.~~ Done: the program starts with no screen, and the image is made.
2. Open a codespace on this repository. It shows whether the page arrives, and as whom. Half done
   (2026-12-20, below): the bench runs there as the codespace's GitHub account and answers through GitHub's
   passing-on of the port, unaided in a codespace made from the 0.16.2 image; the page in a signed-in browser
   has not been looked at.
3. Push a change from it, and pull it at a desk.
4. Decide what is public, then set a real project up.


### The first codespace (2026-12-20)

A two-core codespace was made on this repository from the command line (`gh codespace create`, which needs the
`codespace` scope on the token).

What it showed:

- **The image is pulled**, though it is private: a codespace of the repository that made it may read it.
- **The person is right.** The start script was run with the codespace's GitHub account.
- **The bench was not left running.** The start script started the program and ended at once, and the codespace
  stopped the program before it had said a word. Started by hand it stayed up. The script now stays until the
  program has said where it is, and fails aloud if it has not. With that script put into the running codespace
  and the codespace stopped and started, the bench was up, served `project` as the account, and answered on
  this Mac through `gh codespace ports forward`.
- **A codespace keeps the start command it was made with.** Changing `devcontainer.json` inside it does nothing
  until it is rebuilt.
- **There is no way in from a command line without an SSH server** in the image. This repository's own
  `devcontainer.json` adds one (the `sshd` feature), which is how the above was seen. The one for a project
  to copy does not: a person working in a browser has no use for it.

The **Codespace image** workflow was then run again for 0.16.2 (run 50605331943, passed), and a codespace made
fresh from that image: the bench came up in it unaided, as the account, and answered `project`.

Not seen: the page itself in a browser signed in to GitHub.

## 15. The machine in AWS, and what it reaches (2026-12-20)

The owner asked how a served bench reaches AI models (Bedrock, GitHub Copilot) and documents (S3, SharePoint),
and whether the machine is better run in AWS. This is way B of §13 again, with the sign-in moved out of the
program. Nothing here is built.

### The shape

- **One machine in the company's AWS account**, in a private subnet: `gulliver-bench serve --config`, one clone
  of the project for each person, on a disk that is kept (§13, G1 to G5).
- **A load balancer in front does the sign-in.** An Application Load Balancer can require a sign-in itself
  before it passes a request on, and tells the program who it is in a signed header. So the program needs no
  login page, no cookie of its own and no password store: it needs to check that header, and to refuse a
  request that did not come through the balancer. That is most of S1 and S2 of §12 not written.
- **Who signs people in** is one of two:
  - *Microsoft Entra ID*, the company's own sign-in. The balancer speaks to it directly. Each person then
    needs a GitHub identity for push and pull as well: a GitHub App the company installs, which the bench
    asks for a token for that person.
  - *GitHub*. The balancer cannot speak to GitHub directly; Amazon Cognito stands between. One sign-in then
    serves for both the page and for push and pull.
- **The machine's role** is how it reaches AWS: no keys are stored anywhere.

### What it reaches, and how

| What | How | Whose name |
|---|---|---|
| The project's repository (GitHub) | push and pull over https, with a token for the person | the person |
| Claude through Bedrock | the machine's role; Claude Code is told to use Bedrock | the machine |
| Documents in S3 | the machine's role, to named buckets only | the machine |
| Documents in SharePoint | Microsoft Graph, with an app registered in the company's tenant | the person, or the app |
| GitHub Copilot | the Copilot command-line agent, signed in as a person with a Copilot licence | the person |

- **Ask runs Claude Code** (`crates/bench-core/src/ask.rs`), and Claude Code can use Bedrock in place of
  Anthropic's own service, so in AWS ask needs a setting and the role, and no key. This is the one to do first.
- **Copilot** is a different agent. In a codespace the editor's Copilot works as it does anywhere, with the
  person's licence, but that is the editor and not the bench. For ask to use Copilot, the bench would run
  Copilot's command-line agent in Claude Code's place, pointed at the bench's MCP face. The bench runs the
  named program "as Claude Code is", so this needs the two programs' ways of being run told apart. Not tried.
- **Documents are brought in, or looked up.** A project stays files in a folder. Either a step copies a named
  bucket path or SharePoint library into a folder the bench only reads, or ask's agent is given a connector
  (an MCP server) to S3 or SharePoint and looks things up as it answers. The second adds nothing to the bench.

### Against a codespace for each person

| | Codespace each (way A) | One machine in AWS |
|---|---|---|
| Built | yes (0.16.2) | no |
| Sign-in | GitHub, nothing to write | the balancer; little to write |
| Bedrock, S3 | keys or a sign-in in each codespace; not if they are private to the company's network | the role, and inside the network |
| SharePoint | an app in the tenant, either way | an app in the tenant, either way |
| Copilot | in the editor already | the command-line agent only |
| Who runs it | GitHub | the company |
| Cost | by the hour, for each person | one machine, always on |

### For the owner to decide

1. Entra ID or GitHub for the sign-in. Entra is the simpler balancer and the usual company answer; GitHub is
   one sign-in for everything.
2. Whether ask is to use Copilot at all, or Claude through Bedrock is enough.
3. Documents copied in, looked up by the agent, or both.

### Not known

- Whether Copilot's command-line agent can be run by a served program for many people, each under their own
  licence, and what its terms say of that.
- Whether the company's GitHub lets a GitHub App be installed, and its Microsoft tenant an app be registered.
- How the Cognito step behaves with GitHub, which is not an OpenID provider of the usual kind.
