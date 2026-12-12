// The library pane (DESIGN.md §5.3): every model and schema, and under each its things by package.
// What is listed, how it is grouped and in what order are the bench's; this draws the list. Each
// group, each schema or model and each package folds, and what is folded is kept for the next time
// (remembered.ts). A thing in the list can be selected, like a box in the picture (§5.4).

import { useState } from "react";
import type {
  Contents,
  Kind,
  Library as Listed,
  LibraryEntry,
  SavedView,
  TextSummary,
} from "./bench";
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
  views,
  kept,
  onView,
  onRemoveView,
  texts,
  reading,
  onRead,
  onNewText,
}: {
  library: Listed | null;
  contents: Record<string, Contents | string>;
  shown: string | null;
  chosen: string | null;
  folds: Folds;
  onFold: (key: string, open: boolean) => void;
  onShow: (target: string) => void;
  onChoose: (target: string, id: string) => void;
  /// The saved views of the version on screen, the name of the one that is, and what shows one
  /// and takes one of the person's own away.
  views: SavedView[];
  kept: string | null;
  onView: (view: SavedView) => void;
  onRemoveView: (view: SavedView) => void;
  /// The texts of the version on screen, the one that is open, and what opens one.
  texts: TextSummary[];
  reading: string | null;
  onRead: (name: string) => void;
  /// Starts a text from what is on screen, called what the person says. Nothing when nothing is
  /// on screen to start from.
  onNewText: ((title: string) => void) | null;
}) {
  const [title, setTitle] = useState("");
  // The view of the person's own they have asked to remove, until they say they are sure.
  const [removing, setRemoving] = useState<string | null>(null);
  if (!library)
    return (
      <nav id="library" aria-label="Library">
        <p className="soft">Reading the library…</p>
      </nav>
    );
  const isOpen = (key: string, otherwise: boolean) => folds[key] ?? otherwise;
  const of = (kind: Kind) => library.ids.filter((id) => id.kind === kind);
  // `together` is what shows every one of the kind at once, when the bench offers that.
  const group = (kind: Kind, title: string, together: string | null = null) => {
    const key = `group:${kind}`;
    const open = isOpen(key, true);
    return (
      of(kind).length > 0 && (
        <section className="group" data-kind={kind}>
          <h3>
            <Twist open={open} what={title} onToggle={() => onFold(key, !open)} />
            {together ? (
              <a
                className={shown === together ? "on" : undefined}
                title={`Look at every one of them together: ${together}`}
                onClick={() => onShow(together)}
              >
                {title} ({of(kind).length})
              </a>
            ) : (
              <a onClick={() => onFold(key, !open)}>
                {title} ({of(kind).length})
              </a>
            )}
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
      {group("model", "Models", library.together)}
      {group("schema", "Schemas")}
      {views.length > 0 && (
        <section id="saved-views">
          <h3>Views ({views.length})</h3>
          <ul className="files">
            {views.map((view) => (
              <li key={view.name} className={kept === view.name ? "on" : ""}>
                <a
                  onClick={() => onView(view)}
                  title={[view.about, view.prompt && `Asked for as: ${view.prompt}`, view.file]
                    .filter(Boolean)
                    .join("\n")}
                >
                  {view.title}
                </a>
                <Sign mark={view.change} />
                {view.problems.length > 0 && (
                  <span className="problem small" title={view.problems.join("\n")}>
                    {" "}
                    {view.problems.length}
                  </span>
                )}
                {view.whose === "mine" &&
                  (removing === view.name ? (
                    <button
                      className="remove sure"
                      title="Take your file of this view away"
                      onClick={() => {
                        setRemoving(null);
                        onRemoveView(view);
                      }}
                      onBlur={() => setRemoving(null)}
                    >
                      Remove?
                    </button>
                  ) : (
                    <button
                      className="remove"
                      title="Remove this view of your own"
                      aria-label={`Remove the view ${view.title}`}
                      onClick={() => setRemoving(view.name)}
                    >
                      ×
                    </button>
                  ))}
              </li>
            ))}
          </ul>
        </section>
      )}
      <section id="texts">
        <h3>Texts ({texts.length})</h3>
        <ul className="files">
          {texts.map((text) => (
            <li key={text.name} className={reading === text.name ? "on" : ""}>
              <a onClick={() => onRead(text.name)} title={text.file}>
                {text.title}
              </a>
              <Sign mark={text.change} />
              {text.problems > 0 && (
                <span className="problem small" title="Links that point at nothing">
                  {" "}
                  {text.problems}
                </span>
              )}
            </li>
          ))}
        </ul>
        {onNewText && (
          <form
            onSubmit={(e) => {
              e.preventDefault();
              onNewText(title.trim());
              setTitle("");
            }}
          >
            <input
              id="new-text-title"
              value={title}
              placeholder="Title of a new text"
              onChange={(e) => setTitle(e.target.value)}
            />
            <button id="new-text" title="Start a text from what is on screen">
              Make a text of this
            </button>
          </form>
        )}
      </section>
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
