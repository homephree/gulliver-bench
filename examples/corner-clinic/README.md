# Corner Clinic

**Everything here is invented:** the clinic, its services, the people who work in it and what they use. It is no
real clinic, and nothing in it is taken from one.

Corner Clinic is the bench's **small** example (DESIGN.md §10): about two dozen things across the packages of
[PHASe](https://github.com/homephree/phase)'s core. It is what the tests run on, and what to open first.

## Before opening it

It reads PHASe from PHASe's own repository at a stated version. Once on each machine, in this folder:

```bash
gulliver fetch
```

The README at the top of the repository says how to get the `gulliver` program, and what fetching does.

## What is here

```
bench.yaml, gulliver.yaml      the project file, and the library: PHASe at a version, then this folder
gulliver.lock                  the commit that version of PHASe is; written by gulliver fetch
legend.yaml                    the bands of the map
models/                        id corner-clinic, one file for each package
tests/                         common's regression tests
changes/                       your own changes as you try it; not kept in the repository
```
