#!/usr/bin/env node
// Writes the guide's topic "Licences" (crates/bench-core/guide/licences.md): the bench's own licence, ELK's,
// and every package the lock files name with the licences it is offered under.
//
//   node tools/licences.mjs           writes the topic
//   node tools/licences.mjs --check   fails if the topic is not what would be written (tools/check.sh)
//
// The Rust packages are read by cargo-deny (`cargo install cargo-deny`), the page's from web/package-lock.json.
// The topic is compiled into the program, so every copy of the program carries the licences with it.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const topic = join(root, "crates/bench-core/guide/licences.md");
const read = (path) => readFileSync(join(root, path), "utf8");

/** The bench's own crates: they are the product, not something it is built from. */
const OURS = new Set(["bench-core", "bench-view", "gulliver-bench"]);

/** Every Rust package cargo locks, as [name, version, licences]. */
function rustPackages() {
  const listed = execFileSync("cargo", ["deny", "list", "--layout", "crate", "--format", "json"], {
    cwd: root,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
    maxBuffer: 64 * 1024 * 1024,
  });
  return Object.entries(JSON.parse(listed))
    .map(([crate, { licenses }]) => [...crate.split(" ").slice(0, 2), licenses])
    .filter(([name]) => !OURS.has(name));
}

/** The page's packages that are shipped in it, as [name, version, licences]. */
function pagePackages() {
  const { packages } = JSON.parse(read("web/package-lock.json"));
  return Object.entries(packages)
    .filter(([path, entry]) => path !== "" && !entry.dev)
    .map(([path, entry]) => [path.replace(/^.*node_modules\//, ""), entry.version, [entry.license]]);
}

/** Packages grouped by the licences each is offered under, as Markdown. */
function grouped(packages) {
  const groups = new Map();
  for (const [name, version, licences] of packages) {
    const offered = [...licences].sort().join(" or ");
    groups.set(offered, [...(groups.get(offered) ?? []), `${name} ${version}`]);
  }
  return [...groups.keys()]
    .sort()
    .map((offered) => `**${offered}**\n\n${groups.get(offered).sort().join(", ")}`)
    .join("\n\n");
}

const fenced = (text) => "```text\n" + text.trimEnd() + "\n```";

const written = `---
title: Licences
about: The licence of the bench, of ELK, and of every package built into it.
---

# Licences

This topic is written by \`tools/licences.mjs\` from the lock files. Do not edit it by hand.

Gulliver Bench is licensed under the **Apache License, Version 2.0**. Its text is below.

## ELK

The **Eclipse Layout Kernel**, in its port to Rust, places every picture the bench draws. It is built in as it is
published, unchanged: the package \`elk-layout\` and the \`org-eclipse-elk-*\` packages it brings in. ELK is
licensed under the **Eclipse Public License, Version 2.0**, and that is the licence the bench takes it under. Its
source code is available under that licence from <https://crates.io/crates/elk-layout> and from
<https://github.com/openedges/elk-rs>. The licence's text is below.

## What the program is built from

Every package the program's lock file names, with the licences each is offered under. Where there is a choice,
the bench takes the one that asks least: for most, that its notice is kept; for ELK, the Eclipse Public License.

${grouped(rustPackages())}

## What the page is built from

${grouped(pagePackages())}

## Apache License, Version 2.0

${fenced(read("LICENSE"))}

## Eclipse Public License, Version 2.0

${fenced(read("LICENSES/EPL-2.0.txt"))}
`;

if (process.argv.includes("--check")) {
  if (readFileSync(topic, "utf8") !== written) {
    console.error("crates/bench-core/guide/licences.md is out of date: run `node tools/licences.mjs`.");
    process.exit(1);
  }
} else {
  writeFileSync(topic, written);
}
