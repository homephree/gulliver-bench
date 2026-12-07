// The library pane (DESIGN.md §5.3): every schema and model, and under each its things by package.
// What is listed, how it is grouped and in what order are the bench's; this draws the list and
// remembers what is open. A thing in the list can be selected, like a box in the picture (§5.4).

import { useState } from "react";
import type { Contents, Library as Listed, LibraryEntry } from "./bench";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

function Entry({
  id,
  contents,
  shown,
  chosen,
  onShow,
  onChoose,
}: {
  id: LibraryEntry;
  contents?: Contents | string;
  shown: boolean;
  chosen: string | null;
  onShow: (target: string) => void;
  onChoose: (target: string, id: string) => void;
}) {
  const [open, setOpen] = useState(id.kind === "model");
  const [packages, setPackages] = useState<Set<string>>(new Set());
  const toggle = (name: string) =>
    setPackages((now) => {
      const next = new Set(now);
      if (!next.delete(name)) next.add(name);
      return next;
    });
  return (
    <li className="entry">
      <div className={`id${shown ? " on" : ""}`}>
        <button
          className="twist"
          aria-expanded={open}
          aria-label={open ? `Close ${id.id}` : `Open ${id.id}`}
          onClick={() => setOpen(!open)}
        >
          {open ? "▾" : "▸"}
        </button>
        <a title={`Look at ${id.id}`} onClick={() => onShow(id.target)}>
          {id.id}
        </a>
        <span className="soft small" title={id.files.join("\n")}>
          {plural(id.files.length, "file")}
        </span>
      </div>
      {open &&
        (typeof contents === "string" ? (
          <p className="problem">{contents}</p>
        ) : !contents ? (
          <p className="soft small indent">Reading…</p>
        ) : (
          <ul className="packages">
            {contents.packages.map((p) => (
              <li key={p.name}>
                <div className="package">
                  <button
                    className="twist"
                    aria-expanded={packages.has(p.name)}
                    aria-label={`${packages.has(p.name) ? "Close" : "Open"} the package ${p.name}`}
                    onClick={() => toggle(p.name)}
                  >
                    {packages.has(p.name) ? "▾" : "▸"}
                  </button>
                  <a className={p.unpackaged ? "soft" : ""} onClick={() => toggle(p.name)}>
                    {p.name}
                  </a>
                  <span className="soft small">{p.things.length}</span>
                </div>
                {packages.has(p.name) && (
                  <ul className="things">
                    {p.things.map((t) => (
                      <li key={t.id} title={t.short} className={chosen === t.id ? "on" : ""}>
                        <a onClick={() => onChoose(id.target, t.id)}>{t.name}</a>
                        {contents.kind === "model" && (
                          <span className="soft small"> {t.class}</span>
                        )}
                      </li>
                    ))}
                  </ul>
                )}
              </li>
            ))}
          </ul>
        ))}
    </li>
  );
}

export function Library({
  library,
  contents,
  shown,
  chosen,
  onShow,
  onChoose,
}: {
  library: Listed | null;
  contents: Record<string, Contents | string>;
  shown: string | null;
  chosen: string | null;
  onShow: (target: string) => void;
  onChoose: (target: string, id: string) => void;
}) {
  if (!library)
    return (
      <nav id="library" aria-label="Library">
        <p className="soft">Reading the library…</p>
      </nav>
    );
  const of = (kind: string) => library.ids.filter((id) => id.kind === kind);
  const group = (kind: string, title: string) =>
    of(kind).length > 0 && (
      <>
        <h3>
          {title} ({of(kind).length})
        </h3>
        <ul>
          {of(kind).map((id) => (
            <Entry
              key={id.target}
              id={id}
              contents={contents[id.target]}
              shown={shown === id.target}
              chosen={shown === id.target ? chosen : null}
              onShow={onShow}
              onChoose={onChoose}
            />
          ))}
        </ul>
      </>
    );
  return (
    <nav id="library" aria-label="Library">
      <h2>Library</h2>
      {library.skipped.length > 0 && (
        <div className="problem">
          <strong>{plural(library.skipped.length, "file")} could not be read</strong> and{" "}
          {library.skipped.length === 1 ? "is" : "are"} left out:
          <ul>
            {library.skipped.map((s, i) => (
              <li key={i}>{s}</li>
            ))}
          </ul>
        </div>
      )}
      {library.ids.length === 0 && (
        <p className="soft">
          Nothing is on the library yet. The project's <code>gulliver.yaml</code> says which files
          are.
        </p>
      )}
      {group("schema", "Schemas")}
      {group("model", "Models")}
      {library.tests.length > 0 && (
        <>
          <h3>Tests ({library.tests.length})</h3>
          <ul className="files">
            {library.tests.map((file) => (
              <li key={file} className="soft">
                {file}
              </li>
            ))}
          </ul>
        </>
      )}
    </nav>
  );
}
