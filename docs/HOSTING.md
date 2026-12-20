# Hosting the bench: the options

**Status: a design, not built (2026-12-20).** The owner decided on 2026-12-20 that **the bench stays a desktop
program for now**, and asked for the options to host it on GitHub, AWS, Google Cloud and Azure to be designed in
full: how to make a server for one person and a server for many on each, reaching local file stores and GitHub
for models, and various agents. "Good design but no build." Nothing here is started until the owner says.

[SERVING.md](SERVING.md) is how this was arrived at and what was tried: its §13 turned the design to git, §14 is
the codespace as built (0.16.2), §15 a first look at AWS. This file sets the hosts side by side and takes the
design further. Where the two differ, §19 says so.

"Models" is read both ways here: the project's schemas and models, and where their files live (§9); and the AI
models that agents use (§10).

## 1. What holds on every host

These are the bench's own rules (DESIGN.md §8) and the owner's decisions. Every option below keeps them.

1. **The desktop program is the product.** A hosted bench is the same program started with `serve`, with no
   window. One program (decision 9), one table of commands (rule 1).
2. **A project is files in a folder on a local disk.** Gulliver reads folders, and reads them often. No option
   has the bench read a project a file at a time over a network.
3. **A project is a git repository**, pushed and pulled as code is (SERVING.md §13). What is pushed is what is
   safe.
4. **The person is an argument of every command** (rule 2). Hosting is deciding who that is, and nothing else
   about a command changes.
5. **The bench asks no model itself and keeps no key.** An agent is another program, which reaches the bench by
   its MCP face and is held to what that face offers.
6. **One image.** `codespace/Dockerfile` makes a Linux machine with the program in it. Every host runs that
   image; a host differs in what it puts in front of it and beside it.

## 2. Two shapes, and a third made of the first

```
A bench each                                      One bench for all

person ─https─▶ the host's door ─▶ their own      people ─https─▶ the host's door ─▶ one service
                (signs them in)    container                      (signs them in,    gulliver-bench serve --config
                                   gulliver-bench                  says who each is) a clone for each person
                                     serve bench.yaml                                  and project
                                     --as <them>
                                   their clone, on its disk
```

**The door** is whatever the host puts in front: it ends https, signs a person in, and lets through only who it
should. Every host has one ready-made, and using it is what saves writing a sign-in.

| | a bench each | one bench for all |
|---|---|---|
| The program | as it is today, or nearly (§4.1, §4.2) | `serve --config`: many people, many projects. Not built (SERVING.md §12, §13) |
| What keeps people apart | the host: a container each | the bench's own code |
| One person's slow view, or a fault | theirs alone | everyone's, in that project |
| Shown to work | yes, on GitHub (0.16.2) | no |
| An address | one for each person | one for everyone |
| Cost | by the hour of use, for each person | one machine, always on |
| When it is the right one | first, and for as long as it serves | when people must have one address, or the host must be run centrally |

**A bench each behind one door** is the third: one address, and something behind it that starts a container for
whoever arrives and sends them to it. People get the one-address experience and the program stays as it is. What
starts the containers is the piece to find or write (§6, §7, §8).

## 3. The parts, host by host

What each host calls the part that does each job. Rows marked † were read in the hosts' own documentation on
2026-12-20 (§18); the rest are from general knowledge and are to be confirmed before anything is built on them.

| part | GitHub | AWS | Google Cloud | Azure |
|---|---|---|---|---|
| A bench each runs on | Codespaces † | a Fargate task, or a small EC2 machine | Cloud Workstations †, or a Cloud Run service each | a Container Apps app each |
| One bench for all runs on | nothing: GitHub runs no service of yours | one Fargate task, or one EC2 machine | one Cloud Run service held to one instance, or one VM | one Container Apps app held to one replica |
| The door | GitHub itself | Application Load Balancer, signing in by OpenID Connect † | Identity-Aware Proxy, on Cloud Run directly † | Container Apps' built-in sign-in † |
| Who the door can sign in | GitHub accounts | Entra ID, or anything OpenID Connect; GitHub only through Cognito | Google accounts, or the company's through Google | Entra ID, GitHub, Google, or anything OpenID Connect † |
| How the bench is told who | `GITHUB_USER`, when it starts | a signed header, `x-amzn-oidc-data` † | a signed header, `x-goog-iap-jwt-assertion` † | a header, `X-MS-CLIENT-PRINCIPAL`, not signed † |
| A disk that is kept | the codespace's own | EFS, a folder of it for each person | the workstation's home disk †; Filestore | Azure Files † |
| What the machine is to the cloud | nothing: secrets, or a sign-in from inside | its role | its service account | its managed identity |
| Claude, for Claude Code | a key in a secret, or one of the three clouds | Bedrock † | Vertex AI † | Foundry † |
| Other AI models | Copilot †, GitHub Models | Bedrock's others | Gemini † | OpenAI's, in Foundry † |
| Documents | none of its own | S3 | Cloud Storage | Blob Storage, SharePoint |
| A git host of its own | GitHub | CodeCommit, open to new accounts again † | Secure Source Manager | Azure Repos |
| Where the image is kept | its packages (`ghcr.io`) | ECR | Artifact Registry | Container Registry |
| Secrets | Codespaces secrets | Secrets Manager | Secret Manager | Key Vault |
| Nearest to the UK | the EU, with data residency †; no UK | London | London | UK South |
| The desktop program itself, in a browser | no | application streaming (AppStream) | no service of its own | Azure Virtual Desktop |

## 4. What the program would gain

Five small things, each the same on every host. They are what makes a host a matter of settings. None is built,
and a bench each on GitHub needs none of them.

### 4.1 Listening for a host

Today `serve` listens on this machine's loopback address and refuses a request whose `Host` is not this machine.
That is right at a desk and in a codespace, which passes the port on as if from this machine. Cloud Run,
Container Apps and a load balancer do not: they reach the container over its network, naming the public address.

```
gulliver-bench serve bench.yaml --as ann --listen 0.0.0.0:8796 --public-url https://ann.bench.example.org
```

- **`--public-url` turns the `Host` check round** (SERVING.md §4): a request is answered only if it names that
  address, and a `POST` only if its `Origin` does.
- **`--listen` beyond this machine is refused without `--public-url` and a door** (§4.2). Nobody starts an open
  bench by leaving a setting out.
- **Until this is built, a small proxy in the image does it**: it listens for the host, and passes requests to
  the bench as from this machine. That needs no change to the program, and is safe only behind a door that lets
  in the right person and nobody else.

### 4.2 Who is asking

The person is one of three things, and the program is told which. A type, not a text matched by name:

| `Asker` | where the person comes from | used by |
|---|---|---|
| `Named` | `--as`, or the machine's account name | the desk; a bench each behind a door that admits only that person |
| `ByDoor(Door)` | a header the door adds to each request, checked as that door's documentation says | one bench for all; a bench each behind a door that admits others too |
| `SignedIn` | the bench's own sign-in and cookie, as the Explorer decided them (SERVING.md §3) | a host with no door; the last to build, and perhaps never |

`Door` is an enum with one way of checking each: `AwsLoadBalancer` (the token's signer must be this load
balancer, and its signature must hold against AWS's key for the region), `GoogleProxy` (the token's signature
and the audience it was made for), `AzureContainerApps` (the header is not signed, so the check is that the
request came through the ingress and nothing else can reach the port).

- **A door proves who someone is, not that they may come in.** A load balancer signs in anyone in the company.
  So a bench each takes both `--as ann` and a door, and refuses anyone the door says is not Ann. One bench for
  all asks the git host whether the person may read the project (SERVING.md §13).
- **The name a person's changes go under** is made from what the door says by one rule, in one place
  (`project::person`), so the same person has the same folder at a desk and on every host.
- **A test for each door** with a forged, an expired, a misdirected and a missing header, as the Explorer's
  sign-in has.

### 4.3 Where a project comes from

The bench opens a folder. A hosted bench has to be given one first, and the same script does it everywhere
(`codespace/start.sh`, taken further):

| setting | what it is |
|---|---|
| `GULLIVER_BENCH_PERSON` | who this bench is for. In a codespace, `GITHUB_USER` stands for it |
| `GULLIVER_BENCH_REPOSITORY` | the project's repository, cloned if it is not there already. In a codespace it is there already |
| `GULLIVER_BENCH_PROJECT` | the project file within it; `bench.yaml` if not said |

A project also says what it reads beside itself, since most read a schema from another repository (§9).

### 4.4 Which agent

**Ask** runs Claude Code, and the program named in `GULLIVER_BENCH_ASKER` "as Claude Code is" (`ask.rs`). Other
agents are not run as Claude Code is. So the agent becomes a type, with one function for each that makes its
command line from the same three things: the words, how to reach the bench's MCP face, and what is allowed (§10).

### 4.5 The MCP face over a network

`mcp` speaks to a program on the same machine. For one bench for all, an agent a person runs elsewhere (Copilot
in their editor, Claude on their desk) needs the same face over https, behind the door. It is the last step,
because a door signs in a person at a browser and an agent is not one (§10.3).

## 5. On GitHub

### A bench each: a codespace (built, 0.16.2)

As SERVING.md §14. A person opens a codespace on the project's repository; GitHub makes the machine from the
image, clones the repository as them, and passes the page to their browser behind their GitHub sign-in. The
project needs one file, `.devcontainer/devcontainer.json`, copied from `codespace/devcontainer.json`.

To add, when told:

- **The project's other repositories**, by the list of §9 and not by a line written by hand.
- **Copilot as the agent, with nothing built**: the codespace's editor has Copilot signed in as the person, and
  a file in the project tells it of the bench (`.vscode/mcp.json`, naming `gulliver-bench mcp bench.yaml --as`
  them). Copilot then reads and changes the project by the bench's commands. Not tried.
- **Claude Code in the image**, so that **Ask** in the page works there. It needs a sign-in, a key in a
  Codespaces secret of the person's own, or one of the clouds' settings (§10).

### For many: a codespace each, paid for by the organisation

GitHub runs no service of yours, so there is no one bench for all on GitHub alone. Many people on GitHub is
each person with a codespace, and the organisation's settings doing what a server's would:

| a server would | on GitHub |
|---|---|
| say who may come in | who may read or write the repository |
| be one address | the repository's page: **Code**, **Codespaces** |
| be paid for in one place | the organisation pays, and sets the size, the idle time and how long one is kept |
| be quick to open | a prebuild, so a codespace starts from a made machine |
| keep data in one region | GitHub Enterprise Cloud with data residency: Australia, Brazil, the EU, India, Japan, the US; codespaces there belong to the organisation, never to a person † |

If one address is wanted, GitHub is the sign-in and the repository, and the service runs on one of the clouds
below.

## 6. On AWS

### A bench each

Three ways, smallest first.

1. **A machine and a tunnel.** One small machine with the image, with no public address at all. The person
   reaches it with AWS's own command (`aws ssm start-session`, passing a port on), and opens
   `http://localhost:8796`. AWS's permissions are the sign-in, and the program is unchanged, since the request
   is from this machine. For a person who has the AWS command line; not for anyone else.
2. **A container each behind a load balancer.** A Fargate task for each person from the image, each with a name
   of its own (`ann.bench.example.org`), a load balancer that signs people in with the company's Entra ID, and a
   folder of EFS each for their clone. The load balancer signs in anyone in the company, so each bench checks
   that the person is its own (§4.2). Needs §4.1 and §4.2, or the proxy and one Entra application for each person.
3. **Behind one door.** Fargate does not start a container when a request arrives, so a container each is always
   on, or something starts and stops them. That something is either **Coder**, an open-source product (AGPL-3.0)
   that is a codespaces service run in your own account †, or a small launcher of our own. Coder is the less to
   write and the more to run.

In each, the task's role reaches Bedrock and S3 with no key stored.

### One bench for all

As SERVING.md §15: one Fargate task or one machine, in a private network, running `serve --config`; the load
balancer signs in and adds `x-amzn-oidc-data`; EFS holds a clone for each person and project; the role reaches
Bedrock and S3. The bench checks the header as AWS says to: the signer is this load balancer, the signature
holds, and only that header is believed, since the two beside it are not signed †.

## 7. On Google Cloud

### A bench each

1. **Cloud Workstations**, the nearest thing to a codespace. A configuration names the image; each person has a
   workstation of their own with a home disk that is kept; a port is opened from the browser, behind Google's
   permissions, with nothing written; it stops when idle †. The image has to keep running of itself and add its
   user when it starts, not when it is built †, so the start script changes a little. The workstation's service
   account reaches Vertex AI and Cloud Storage.
2. **A Cloud Run service each**, with Identity-Aware Proxy on it and one person allowed through †. It starts
   when they arrive and stops when they leave, which is the launcher for nothing. Its disk is memory, so the
   clone is made at each start and work is pushed to be kept (§11), or a Filestore share is mounted. Needs
   §4.1, or the proxy.
3. **A machine and a tunnel**, as on AWS (`gcloud compute start-iap-tunnel`).

### One bench for all

One Cloud Run service held to one instance (one thread owns a project, and the clones are on its disk), with
Identity-Aware Proxy on it. The bench reads who from the signed header and checks it; Google says not to believe
the plain headers beside it †. The service account reaches Vertex AI and Cloud Storage. For clones that are
kept, a VM with a disk of its own is safer than a share: Cloud Run mounts a share with file locking off †, and
git wants locks.

## 8. On Azure

### A bench each

1. **A Container Apps app each**, with the built-in sign-in (Entra ID) and scaling from nothing on a request †:
   it wakes when the person arrives and sleeps when they leave, so no launcher is needed. Azure Files holds
   their clone †. The app's managed identity reaches Foundry and Blob Storage. The sign-in admits anyone in the
   tenant unless the Entra application is set to named people only, so the bench checks the person (§4.2), or
   there is an Entra application for each. Needs §4.1, or the proxy.
2. **A codespace.** GitHub's codespaces run on Azure and bill through it; for a company on both, it is the Azure
   answer already.
3. **The desktop program itself, in a browser.** Azure Virtual Desktop gives a person a Windows desktop in a
   browser, and the bench installs there as it does on any Windows machine. No hosting is written at all. It
   costs a desktop for each person and feels like one.
4. **A machine and a tunnel**, as on AWS (Azure Bastion).

### One bench for all

One Container Apps app held to one replica, with the built-in sign-in. It adds `X-MS-CLIENT-PRINCIPAL`, which
is not signed, so the bench must be reachable only through the ingress. Azure Files holds the clones; the
managed identity reaches Foundry. **SharePoint is nearest here**: the Entra application that signs people in can
also be given leave to read their documents through Microsoft Graph.

## 9. Files, stores, and GitHub for models

**The bench always opens a folder.** A store on a network is mounted or copied so that it is one. What kind of
store can be what:

| what is kept | what it must do | at a desk | hosted |
|---|---|---|---|
| **The project**: schemas, models, variants, changes, texts, saved views. A clone of its repository | everything a disk does: write in place, rename, lock | the person's disk | the machine's own disk, thrown away and so pushed (§11); or a file share (EFS, Filestore, Azure Files) where work not yet pushed must outlast a stop |
| **What the project reads beside it**: a schema from another repository, such as PHASe | be read | a checkout beside it | fetched at a stated version when the machine is made |
| **Documents**: reports, sheets, earlier models. For an agent to read | be read | any folder | a bucket (S3, Cloud Storage, Blob Storage) or SharePoint: copied into a folder the bench only reads, or looked up by the agent |
| **The server's own**: sessions. One bench for all only, and only with the bench's own sign-in | a small database file | none | the server's folder, never a project's |

- **A bucket cannot hold a project.** It has no rename and no writing in place, and mounted as a folder it is
  not a whole file system †. Buckets are for documents, read only.
- **A disk that is thrown away is the simplest and the quickest**, and is enough wherever work is pushed as it
  is made. A kept disk is for a bench each that sleeps with work not yet shared.

### GitHub for models

Two things come from GitHub: the project, and what it reads.

- **The project** is cloned as the person, so the git host's own permissions say who may read and who may write
  (SERVING.md §13). In a codespace GitHub does this. Elsewhere the clone needs a token: the person's own, kept
  in the host's secrets, for a bench each; a GitHub App the organisation installs, for one bench for all, which
  pushes as itself with the person as the author of each commit.
- **What it reads** is named in the project's own library file, as Gulliver has allowed since 0.16.2: a source
  that is a repository at a version, fetched by `gulliver fetch` and held by `gulliver.lock`. The owner chose
  this on 2026-12-20, so the list below is **not needed** and is kept only to show what it would have been. A
  hosted bench fetches when it starts, with Gulliver's own program, which the image carries from 0.18.0 on
  (PUBLISHING.md, P3). The bench itself does not fetch.
- ~~What it reads is a list in the project, read by the start script and by nothing else:~~

  ```yaml
  # hosted.yaml, beside bench.yaml: what a hosted bench fetches before it starts.
  beside:
    - repository: https://github.com/homephree/phase
      at: v0.13.0          # a tag, a branch or a commit
      into: ../phase       # where the project's library file looks for it
  ```

  This stands in for what is asked of Gulliver in DESIGN.md §15, "a library entry that names a repository".
  When Gulliver has that, the list goes, and a desk gains the same.
- **Where the repository must stay in one country**, it leaves github.com: GitHub's data residency (no UK), or a
  git host in the cloud's own region (CodeCommit in London, Secure Source Manager, Azure Repos). The bench does
  not mind which: it needs somewhere to clone from and push to.

## 10. Agents

An agent meets the bench in one of two directions, and both end at the same MCP face.

### 10.1 The bench starts the agent: Ask

Today (`ask.rs`): the bench runs Claude Code with no terminal, gives it the bench's own MCP face for the same
project and person, turns its own tools off, and allows it the commands that read and the one that keeps a view.
What was kept is read from the files, not from what the agent says.

**The design:** `Agent` is an enum. Each agent has one function that makes its command line, tested as plain
data. `GULLIVER_BENCH_AGENT` says which; `GULLIVER_BENCH_ASKER` stays, to say where the program is.

| agent | run with no terminal | given the bench's face | held to what is allowed | its model comes from | fits |
|---|---|---|---|---|---|
| **Claude Code** | `--print` | `--mcp-config`, and no other servers | `--tools ""`, `--allowedTools` | a person's sign-in or key; Bedrock, Vertex AI or Foundry by a setting each † | every host; the three clouds with no key at all |
| **Copilot's command line** | `-p` † | `--additional-mcp-config` † | `--allow-tool`; with `-p` nothing runs that is not allowed † | a person's Copilot licence: a token of their own, never an organisation's † | a bench each. Not one bench for all |
| **Gemini's command line** | `-p` † | `mcpServers` in its settings file † | by names of servers and tools; the settings' names differ by version † | Vertex AI, through the machine's service account † | Google Cloud |
| **Codex's command line** | `codex exec` † | `[mcp_servers]` in its settings file † | reported not to work with no terminal: a call to an MCP tool is cancelled unless every check is turned off † | OpenAI, or Azure's, set for the person and not the project † | Azure, once that fault is gone |

- **The limit moves into the bench.** Today Claude Code is told which tools it may use. Instead the face itself
  offers no more: `gulliver-bench mcp bench.yaml --as ann --only <commands>`. Whatever the agent, it cannot call
  what is not there. The agent's own allowing is a second fence, not the only one.
- **An agent whose own tools cannot be turned off is not offered for Ask.** Ask promises that nothing is touched
  but through the bench. An agent with a shell breaks that promise whatever the face offers.
- **The model follows the host.** On AWS, Google Cloud and Azure, Claude Code uses the cloud's own Claude
  through the machine's role, so the rule holds: the bench keeps no key, and neither does the machine.
- **For one bench for all, Ask runs on the server** as the signed-in person, on their clone. What it spends is
  the machine's, so who asked what is written down for each call.

### 10.2 The person's agent reaches the bench

At a desk and in a codespace, any agent that speaks MCP is told
`gulliver-bench mcp bench.yaml --as <person>`: Claude Code, Claude's desktop program, Copilot in an editor. This
is built (B7), and is how Copilot fits best: the person's Copilot, under their own licence, with the bench as its
tool.

### 10.3 From elsewhere, to one bench for all

The MCP face over https (§4.5), at `/p/{project}/mcp`. The hard part is not the protocol, which the library the
bench uses already speaks. It is that a door signs in a person at a browser, and an agent needs a token it can
carry. Each host has a way, each different, so this is designed only when one bench for all exists.

### Copilot, plainly

| where | how | stands |
|---|---|---|
| A codespace, or a desk | the editor's Copilot, with the bench as its tool (§10.2) | nothing to build; not tried |
| A bench each, for **Ask** in the page | Copilot's command line as the `Agent`, with the person's own token in their secrets | needs §4.4 |
| One bench for all | not offered: the server would hold every person's token | by design |

## 11. Keeping work, and sharing it

Rule 6 of DESIGN.md §8 is "No git". It stands, and it is the owner's to change. Three levels, each enough for
the one before:

| level | what | the program | who it suits |
|---|---|---|---|
| **By hand** | the person commits and pushes, in the codespace's own source control | no git | people who push code already. As built |
| **A keeper beside the program** | a script in the image: it clones at the start, and every few minutes and at a stop commits what is under `changes/<person>/` to a branch of that person's own and pushes it | no git | any bench each whose disk is thrown away. Nothing is lost; sharing with everyone is still by hand |
| **Two commands** | **receive** what others pushed, **send** what is shared, each a button in the page | runs the `git` program, in one module and nowhere else, as `kernel.rs` is the one module that touches Gulliver | people who do not push code. Needs rule 6 changed |

- **The `git` program, not a library**, so that it signs in as the person's own git does on that machine. What
  it answers is a type: nothing new, so many received, refused, or these files in conflict.
- **A person's own changes never conflict**: they are in a folder of their own. Sharing, compacting and adopting
  write where others do, so the second person receives first, and is told so (SERVING.md §13).
- **Adopt through a pull request** stays open (SERVING.md §13, decision 3).

## 12. Keeping it safe

| what | how |
|---|---|
| Nobody reaches a bench but through its door | `--listen` beyond this machine is refused without a door (§4.1); the container's port is open to the door alone |
| A page from another site cannot act as the person | the `Host` and `Origin` checks, turned to the public address (§4.1) |
| A person is who the door says | each door's header checked as its documentation says, and tested with forgeries (§4.2) |
| A person sees only what they may | a bench each: the bench checks the person is its own. One for all: the git host is asked (SERVING.md §13) |
| Nothing reaches beyond the project | the commands marked `Reach::Machine` are not answered by a hosted bench (SERVING.md §5); writing by path is held in `files::Place::of` already |
| An agent does only what the face offers | `mcp --only`, and no agent with tools of its own (§10.1) |
| No key in the image, the repository or the program | the machine's role where there is one; the host's secrets otherwise, named in settings and never written in them |
| What happened can be read afterwards | each call written with who, what and when; each Ask with what it spent |

## 13. Where the data lives

| | github.com | GitHub with data residency | AWS | Google Cloud | Azure |
|---|---|---|---|---|---|
| The repository | the US | the region chosen: no UK † | London, in CodeCommit or a git host run there | London, the same | UK South, the same |
| The machine and its disk | a codespace's region, the Netherlands nearest | the region chosen † | London | London | UK South |
| The AI model | wherever GitHub runs it | the same | to be checked model by model: some are reached only by a route across regions | the same | the same |

For a rule that the project stays in the UK, GitHub is out for the repository and the three clouds are in, with
the repository hosted in the cloud too. The AI model is the part to check last and most carefully, since each
question carries some of the project with it.

## 14. What it costs, in kind

No figures here that were not read. One was, in GitHub's documentation on 2026-12-19: a codespace is $0.18 an
hour for two cores, and $0.07 a month for each gigabyte kept. The clouds' prices are to be read when a host is
chosen.

| | paid for | when nobody is using it |
|---|---|---|
| A codespace each | by the hour, each person | nothing but the disk |
| A Cloud Run or Container Apps app each | by the second of use | nothing but the disk |
| A Cloud Workstation each | by the hour, plus a charge for the service | the disk |
| A Fargate task each | by the hour, always on unless something stops it | the same as in use |
| One bench for all | one small machine, always | the same as in use |
| A desktop each, streamed | a Windows desktop by the hour or the month | by the plan |

## 15. The order of building, if it is told

Each step is usable and tested alone, and none is begun until told. H0 is done.

| step | what | the program | done when |
|---|---|---|---|
| **H0** | A bench each on GitHub: the image, the start script, the codespace | unchanged | Done, 0.16.2 (SERVING.md §14) |
| **H1** | **A bench each, anywhere.** The start script takes the person, the repository and what is beside it (§4.3, §9); a proxy in the image; a template for each host that makes one person's bench | unchanged | on each host a person opens their own address and sees their project, as themselves, and another person is turned away |
| **H2** | **Listening for a host, and the door.** `--listen`, `--public-url`, `Asker` and the three doors (§4.1, §4.2). The proxy goes | changed, a little | the forged, expired, misdirected and missing headers are refused for each door |
| **H3** | **The keeper** (§11) | unchanged | a container is destroyed mid-work and the work is on the person's branch |
| **H4** | **Agents by a setting.** `Agent`, `mcp --only`, Claude Code through each cloud's own Claude; then Copilot, Gemini and Codex, each tried (§10) | changed | Ask keeps a view on each host with no key stored; a test holds each agent's command line |
| **H5** | **Receive and send** (§11). Rule 6 changed first | changed | two people share through the page alone, and the second is told to receive first |
| **H6** | **One bench for all.** `serve --config`, a clone for each person and project, the project list, roles asked of the git host (SERVING.md §12 and §13, with H2's doors in place of a sign-in of our own) | changed, the most | two people at one address each see only their own changes, and each other's once shared |
| **H7** | **Documents**: a bucket copied in, read only; SharePoint; or a connector for the agent | changed | Ask answers from a document the project does not hold |
| **H8** | **The MCP face over a network** (§4.5, §10.3) | changed | a person's own agent, elsewhere, works on their clone on the server |

H1 to H3 give every host a bench each. H6 is the only large step, and nothing before it is thrown away by it.

## 16. For the owner to decide

1. **Whether any of this is built**, and when. Decided 2026-12-20: not now.
2. **Which host first.** GitHub is built. Of the clouds, Google Cloud and Azure give a bench each with the least
   written, because each starts a container on a request; AWS needs something to start them.
3. **A bench each, or one bench for all**, as the thing to aim at. Recommended: a bench each, on every host, and
   one bench for all only when one address is asked for.
4. **Rule 6: whether the program runs git** (§11). The keeper needs no change to it; receive and send do.
5. **Which agents Ask is to offer** (§10). Recommended: Claude Code through the host's own Claude first, since it
   needs no key and no new agent; Copilot through the person's editor, which needs nothing built.
6. **Where a project must live** (§13). It decides whether GitHub can hold the repository at all.
7. **Entra ID or GitHub as the sign-in** on a cloud (SERVING.md §15, decision 1).

## 17. Not known

To be tried before anything is promised. The first three decide H1.

- Whether a request through Cloud Workstations' port, Cloud Run, Container Apps or a load balancer can be made to
  look as from this machine by a proxy, with the page still working. It does through a codespace.
- Whether Container Apps removes an `X-MS-CLIENT-PRINCIPAL` that a caller sends of their own. The bench's trust in
  that header rests on it.
- How long a container takes to start from nothing with the image as it is, which has a window's libraries in it.
- Whether a clone on a file share is quick enough and safe: git on EFS, Filestore and Azure Files.
- Whether **Ask** runs on a machine with no screen. It is built to run with no terminal; the codespaces tried so
  far did not ask.
- Whether Claude Code reaches Bedrock, Vertex AI and Foundry from a container with only the machine's own
  identity, and which of Claude's models each offers in London or UK South.
- Whether Copilot's command line and Gemini's can have their own tools turned off entirely, which Ask needs.
- Whether the token a codespace is given serves Copilot's command line. The documentation suggests not.
- What Coder asks of whoever runs it.

## 18. What was read

On 2026-12-20, in each product's own documentation unless said:

- **GitHub**: data residency's regions, and codespaces there (generally available since April 2026, owned by the
  organisation only); Copilot's command line: `-p`, `--allow-tool`, `--additional-mcp-config`, and the token it
  takes (`COPILOT_GITHUB_TOKEN`, a person's fine-grained token with the Copilot Requests permission).
- **AWS**: the load balancer's sign-in and its three headers, of which one is signed; CodeCommit's return to new
  accounts (November 2025).
- **Google Cloud**: Cloud Workstations' ports, idle time, home disk and what an image must do; Identity-Aware
  Proxy on Cloud Run and its signed header; Cloud Run's mounts (a bucket, a share with locking off, memory).
- **Azure**: Container Apps' built-in sign-in and whom it signs in; scaling to nothing; Azure Files as a mount.
- **Claude Code**: its settings for Bedrock, Vertex AI and Foundry.
- **Gemini's and Codex's command lines**: running with no terminal, MCP servers, Vertex AI and Azure. The fault
  in Codex is from a report on its repository, not its documentation.
- **Coder**: its licence and what it runs on, from its own pages.

Not read, and so not marked † in §3: Secure Source Manager, Azure Repos, Azure Virtual Desktop, AppStream, the
regions' names, which regions github.com's own codespaces run in, GitHub Models, and what each cloud's Claude
offers in which region.

## 19. Against SERVING.md

| SERVING.md | here |
|---|---|
| §13: way A (a machine each, from the git host) and way B (one address) | the same two shapes, named a bench each and one bench for all, on four hosts |
| §15: in AWS, one machine for everyone | a bench each is recommended first on every host, AWS included, because the program is unchanged; one bench for all is H6 |
| §12 and §13: a sign-in of the bench's own (S2, S4, G2) | the host's door does it; the bench checks a header (§4.2). A sign-in of our own is last, and perhaps never |
| §9: Ask left out of a served bench, since it would mean the server holding a key | Ask runs on the server with the machine's own identity, and no key (§10.1) |
| §9: an agent's way in over the network, left out | designed as the last step (§4.5, §10.3) |
