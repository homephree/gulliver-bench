---
title: In a codespace
about: Working on a project in a browser, on a machine GitHub makes for you from the project's repository.
---

# In a codespace

A project kept in a repository on GitHub can be worked on with nothing installed. GitHub makes a machine from the
repository for the person who asks: a **codespace**. It is theirs alone, it has the repository's files on its own
disk, and it is signed in to GitHub as them. The bench runs there and its page comes to their browser.

It is the same program and the same page as at a desk. What differs is how the work reaches other people: by
pushing and pulling, as code does.

## What a person needs

- A GitHub account that can read the project's repository, and write to it if they are to share anything.
- Leave to use codespaces. A personal account has some hours of them each month for nothing. An organisation
  decides whether its people may use them, and who pays.

## Opening one

On the repository's page: **Code**, **Codespaces**, **Create codespace**. The first time takes a minute or two. A
tab opens with the bench's page in it, on the project. If no tab opens, the **Ports** panel of the codespace lists
**Gulliver Bench**, and the globe beside it opens the page.

The page's address is the person's own. It asks for their GitHub sign-in, and nobody else is let in.

A codespace stops when it has been left for a while and starts again when it is opened; the page comes back with
it. What was not pushed is still on its disk, until the codespace is deleted.

## Who you are

In a codespace your name is your GitHub name, and your changes are kept under it, in `changes/` and your name. That
is what keeps two people's changes apart when both are pushed. See *Opening a project*.

## Sharing, and seeing what others shared

The bench runs no git commands; the codespace does. Its **Source Control** panel shows what you changed, and
commits, pushes and pulls.

| to | do this |
|---|---|
| keep your own changes safe | commit and push. They are files under your own name, so they never clash with anyone's |
| share a variant with everyone | share it in the bench (see *Sharing a variant*), then commit and push |
| see what others shared or adopted | pull. The page follows the files, and draws what arrived |
| adopt a variant | adopt it in the bench (see *Adopting a variant*), then commit and push |

Two people who share into the same variant, or adopt, at once meet as two people editing the same file do: the
second to push is told to pull first. Pull, look at what arrived, and share again.

Everyone who can read the repository can read what is pushed to it, your unshared changes too.

## Setting a project up for it

A project says how its codespace is made in one file, `.devcontainer/devcontainer.json`, at the top of its
repository. The program's repository has one to copy, `codespace/devcontainer.json`:

```json
{
  "name": "Gulliver Bench",
  "image": "ghcr.io/homephree/gulliver-bench:latest",
  "forwardPorts": [8796],
  "portsAttributes": {
    "8796": { "label": "Gulliver Bench", "onAutoForward": "openBrowser" }
  },
  "postStartCommand": "gulliver-bench-in-a-codespace bench.yaml"
}
```

- **`image`** is a machine with the program in it. `latest` is the newest; a version in its place, such as
  `0.16.0`, keeps a project on the program it was made with.
- **`postStartCommand`** serves the project each time the codespace starts. Name the project file where it is, if
  it is not `bench.yaml` at the top.
- **What the library reads from another repository** has to be fetched as well. The image has Gulliver's own
  program in it, from 0.18.0 on. A library that names a repository (`sources:` in `gulliver.yaml`) adds a line
  that fetches it when the codespace is made: `"onCreateCommand": "gulliver fetch"`, run in the folder the
  library file is in.

The image is kept with the program's repository, and its owner says who may fetch it: everyone, or the
repositories named in the image's own settings.

If the page does not come, `/tmp/gulliver-bench.log` in the codespace has what the program said.
