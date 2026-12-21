---
title: Installing the program
about: Getting the program onto a computer, opening it the first time, and running it from a terminal.
---

# Installing the program

Gulliver Bench is **one program**. Its window, its command line, the tools it gives an agent and the page it gives
a browser are all in it, and so is Gulliver, which reads the files. Nothing else is installed with it, and it asks
nothing of the network.

## Where it is

Each version is a release on the program's repository: <https://github.com/homephree/gulliver-bench/releases>.
A release holds what the table below names, the licences, and `SHA256SUMS`, a checksum for each file.

## What you are given

| system | what you are given | to install it |
|---|---|---|
| macOS, on Apple silicon | a disk image, `.dmg` | open it, and drag **Gulliver Bench** into Applications |
| Windows | an installer, `-setup.exe` | run it. It installs for you alone and needs no administrator |
| Linux | a `.deb` for Debian and Ubuntu, an `.rpm` for Fedora | `sudo apt install ./Gulliver*.deb`, or `sudo dnf install ./Gulliver*.rpm` |

## Opening it the first time

The program is not signed with a developer's name, so the system asks before it opens it the first time.

- **macOS** says it could not verify the program. Open **System Settings**, **Privacy & Security**, find the line
  about Gulliver Bench and choose **Open Anyway**. It asks once.
- **Windows** says it protected your PC. Choose **More info**, then **Run anyway**.

Then open a project: see *Opening a project*. A project kept on GitHub can be worked on with nothing installed:
see *In a codespace*. The program carries no project. A project is a folder of your own, or
one you were handed; the two examples, Corner Clinic and Northvale, are in the program's repository.

## From a terminal

The same program answers from a terminal, to an agent and to a browser: see *The command line*. Where it is:

| system | the program |
|---|---|
| macOS | `/Applications/Gulliver Bench.app/Contents/MacOS/gulliver-bench` |
| Windows | `%LOCALAPPDATA%\Gulliver Bench\gulliver-bench.exe` |
| Linux | `/usr/bin/gulliver-bench`, which a terminal knows by name already |

On macOS, this has a terminal know it as `gulliver-bench`:

```
sudo ln -s "/Applications/Gulliver Bench.app/Contents/MacOS/gulliver-bench" /usr/local/bin/gulliver-bench
gulliver-bench help
```

Where the guide writes `gulliver-bench`, the whole path does as well. An agent is given the whole path when a
terminal does not know the name: see *Working with an agent*.

On Windows a console window opens beside the program's window. It is where the program says what went wrong, and
closing it closes the program.

## A newer version

`gulliver-bench --version` says which version you have, and the releases page says which is the newest. The
program does not look for one itself. Install the newer one over the one you have. What the program remembers on this computer, which project was open last and how
you left the page, is kept.

## From its source

In a checkout of the program's repository, `tools/install.sh` builds the program and installs it for your terminal,
and `tools/package.sh` makes what is described above for the system it is run on. The README says what both need.
