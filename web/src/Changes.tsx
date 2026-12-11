// The list of a variant's changes (DESIGN.md §5.5): newest first, what each broke, Undo, and what
// the check finds wrong. All of it is the bench's answer to `changes`.

import { useEffect, useState } from "react";
import { call, type Changes as Listed, type Shared, type VariantSummary } from "./bench";

export function Changes({
  variant,
  summary,
  turn,
  onUndone,
  onShared,
  onGo,
  onGuide,
  onClose,
}: {
  variant: string;
  /// What `variants` says of it: whether it is shared, and how many changes are the person's own.
  summary: VariantSummary | undefined;
  /// Counts the times the library has been read again, so the list is too.
  turn: number;
  onUndone: () => void;
  /// Called when the person's changes have been shared, with the name they are shared under.
  onShared: (name: string) => void;
  /// Goes to a thing a failure of the check names.
  onGo: (target: string, id: string) => void;
  onGuide: (topic: string) => void;
  onClose: () => void;
}) {
  const [listed, setListed] = useState<Listed | null>(null);
  const [problem, setProblem] = useState("");
  useEffect(() => {
    call<Listed>("changes", { variant }).then(setListed, (e) => setProblem(String(e)));
  }, [variant, turn]);
  const undo = () =>
    call("undo", { variant }).then(
      () => {
        setProblem("");
        onUndone();
      },
      (e) => setProblem(String(e)),
    );
  // Sharing: the name and the line asked of a variant not shared yet, and what the bench said.
  const [name, setName] = useState("");
  const [about, setAbout] = useState(summary?.about ?? "");
  const [shared, setShared] = useState<Shared | null>(null);
  const share = (overrule: "stop" | "write") => {
    const named = summary?.shared ? {} : { ...(name ? { name } : {}), about };
    call<Shared>("share", { variant, ...named, overrule }).then(
      (answer) => {
        setProblem("");
        setShared(answer);
        if (answer.written) onShared(answer.variant);
      },
      (e) => setProblem(String(e)),
    );
  };
  const changes = listed?.changes ?? [];
  return (
    <div id="changes" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <section className="sheet" aria-label="Changes">
        <div className="head">
          <h2>
            Changes in <em>{variant}</em>
          </h2>
          <span>
            <button title="Take back your last change" disabled={!changes[0]?.mine} onClick={undo}>
              Undo
            </button>
            <button
              className="help"
              title="How to: editing"
              aria-label="The guide: editing"
              onClick={() => onGuide("editing")}
            >
              ?
            </button>
            <button className="close" title="Close" aria-label="Close" onClick={onClose}>
              ×
            </button>
          </span>
        </div>
        {problem && <p className="problem">{problem}</p>}
        {summary && summary.changes > 0 && (
          <form
            id="share"
            onSubmit={(e) => {
              e.preventDefault();
              share("stop");
            }}
          >
            {!summary.shared && (
              <>
                <label>
                  Share as{" "}
                  <input
                    id="share-name"
                    value={name}
                    placeholder={variant}
                    onChange={(e) => setName(e.target.value)}
                  />
                </label>
                <label>
                  What it is for{" "}
                  <input
                    id="share-about"
                    value={about}
                    onChange={(e) => setAbout(e.target.value)}
                  />
                </label>
              </>
            )}
            <button
              id="share-it"
              className="go"
              title="Move your changes to where everyone on the project reads them"
            >
              Share {summary.changes === 1 ? "your change" : `your ${summary.changes} changes`}
            </button>
            <a onClick={() => onGuide("sharing")} title="How to: sharing">
              ?
            </a>
          </form>
        )}
        {shared && !shared.written && (
          <section id="overrules">
            <p className="problem">
              Nothing was shared: it would overrule what is in <em>{shared.variant}</em> already.
            </p>
            <ul>
              {shared.overrules.map((overrule, i) => (
                <li key={i} className="small">
                  <a
                    className="go-to"
                    title="Go to it"
                    onClick={() => onGo(overrule.target, overrule.id)}
                  >
                    {overrule.name}
                  </a>{" "}
                  <span className="soft">
                    {overrule.property || overrule.what}
                    {overrule.by.length > 0 && `, put there by ${overrule.by.join(" and ")}`}
                  </span>
                  <div className="detail">
                    {overrule.theirs.length > 0 ? (
                      <del>{overrule.theirs.join(", ")}</del>
                    ) : (
                      "taken away"
                    )}{" "}
                    {overrule.yours.length > 0 ? (
                      <ins>{overrule.yours.join(", ")}</ins>
                    ) : (
                      "taken away"
                    )}
                  </div>
                </li>
              ))}
            </ul>
            <button id="share-anyway" onClick={() => share("write")}>
              Share all the same
            </button>
          </section>
        )}
        {listed && changes.length === 0 && <p className="soft">No changes yet.</p>}
        <ol>
          {changes.map((change) => (
            <li key={change.file} className={change.broke.length ? "broke" : ""}>
              <strong>{change.what}</strong>
              <div className="soft small" title={change.file}>
                {[change.who, change.when].filter(Boolean).join(", ")}{" "}
                <code>{change.file.split("/").pop()}</code>
              </div>
              {change.broke.map((message, i) => (
                <p key={i} className="problem small">
                  {message}
                </p>
              ))}
            </li>
          ))}
        </ol>
        {listed && (
          <>
            <h3>
              The check{" "}
              <a onClick={() => onGuide("reading-a-check")} title="How to: reading a check">
                ?
              </a>
            </h3>
            {listed.failures.length === 0 ? (
              <p className="soft small">Nothing is wrong in what this variant changes.</p>
            ) : (
              listed.failures.map((failure, i) => (
                <p key={i} className="problem small">
                  <strong>{failure.target}</strong> {failure.message}
                  {failure.things.map((thing) => (
                    <a
                      key={thing.id}
                      className="go-to"
                      title="Go to it"
                      onClick={() => onGo(failure.target, thing.id)}
                    >
                      {thing.name} →
                    </a>
                  ))}
                </p>
              ))
            )}
          </>
        )}
      </section>
    </div>
  );
}
