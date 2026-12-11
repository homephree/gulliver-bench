// The library pane (DESIGN.md §5.3): every model and schema, and under each its things by package.
// What is listed, how it is grouped and in what order are the bench's; this draws the list. Each
// group, each schema or model and each package folds, and what is folded is kept for the next time
// (remembered.ts). A thing in the list can be selected, like a box in the picture (§5.4).

import type { Contents, Kind, Library as Listed, LibraryEntry } from "./bench";
import { Sign } from "./Words";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

/// What is open in the list, by what it is: `group:model`, `entry:model:@id`, `package:model:@id/Name`.
/// What is not said is as it starts: the groups and the models open, the schemas and the packages
/// shut.
export type Folds = Record<string, boolean>;

function Twist({ open, what, onToggle }: { open: boolean; what: string; onToggle: () => void }) {
  return (
    <button
      className="twist"
      aria-expanded={open}
      aria-label={`${open ? "Close" : "Open"} ${what}`}
      onClick={onToggle}
    >
      {open ? "▾" : "▸"}
    </button>
  );
}

function Entry({
  id,
  contents,
  shown,
  chosen,
  isOpen,
  onFold,
  onShow,
  onChoose,
}: {
  id: LibraryEntry;
  contents?: Contents | string;
  shown: boolean;
  chosen: string | null;
  isOpen: (key: string, otherwise: boolean) => boolean;
  onFold: (key: string, open: boolean) => void;
  onShow: (target: string) => void;
  onChoose: (target: string, id: string) => void;
}) {
  const key = `entry:${id.target}`;
  const open = isOpen(key, id.kind === "model");
  const changed =
    typeof contents === "object" && contents.packages.some((p) => p.things.some((t) => t.change));
  return (
    <li className="entry">
      <div className={`id${shown ? " on" : ""}`}>
        <Twist open={open} what={id.id} onToggle={() => onFold(key, !open)} />
        <a title={`Look at ${id.id}`} onClick={() => onShow(id.target)}>
          {id.id}
        </a>
        {changed && <Sign mark="changed" />}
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
            {contents.packages.map((p) => {
              const key = `package:${id.target}/${p.name}`;
              const open = isOpen(key, false);
              const toggle = () => onFold(key, !open);
              return (
                <li key={p.name}>
                  <div className="package">
                    <Twist open={open} what={`the package ${p.name}`} onToggle={toggle} />
                    <a className={p.unpackaged ? "soft" : ""} onClick={toggle}>
                      {p.name}
                    </a>
                    {p.things.some((t) => t.change) && <Sign mark="changed" />}
                    <span className="soft small">{p.things.length}</span>
                  </div>
                  {open && (
                    <ul className="things">
                      {p.things.map((t) => (
                        <li key={t.id} title={t.short} className={chosen === t.id ? "on" : ""}>
                          <a onClick={() => onChoose(id.target, t.id)}>{t.name}</a>
                          <Sign mark={t.change} />
                          {contents.kind === "model" && (
                            <span className="soft small"> {t.class}</span>
                          )}
                        </li>
                      ))}
                    </ul>
                  )}
                </li>
              );
            })}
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
  folds,
  onFold,
  onShow,
  onChoose,
}: {
  library: Listed | null;
  contents: Record<string, Contents | string>;
  shown: string | null;
  chosen: string | null;
  folds: Folds;
  onFold: (key: string, open: boolean) => void;
  onShow: (target: string) => void;
  onChoose: (target: string, id: string) => void;
}) {
  if (!library)
    return (
      <nav id="library" aria-label="Library">
        <p className="soft">Reading the library…</p>
      </nav>
    );
  const isOpen = (key: string, otherwise: boolean) => folds[key] ?? otherwise;
  const of = (kind: Kind) => library.ids.filter((id) => id.kind === kind);
  const group = (kind: Kind, title: string) => {
    const key = `group:${kind}`;
    const open = isOpen(key, true);
    return (
      of(kind).length > 0 && (
        <section className="group" data-kind={kind}>
          <h3>
            <Twist open={open} what={title} onToggle={() => onFold(key, !open)} />
            <a onClick={() => onFold(key, !open)}>
              {title} ({of(kind).length})
            </a>
          </h3>
          {open && (
            <ul>
              {of(kind).map((id) => (
                <Entry
                  key={id.target}
                  id={id}
                  contents={contents[id.target]}
                  shown={shown === id.target}
                  chosen={shown === id.target ? chosen : null}
                  isOpen={isOpen}
                  onFold={onFold}
                  onShow={onShow}
                  onChoose={onChoose}
                />
              ))}
            </ul>
          )}
        </section>
      )
    );
  };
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
      {group("model", "Models")}
      {group("schema", "Schemas")}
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
