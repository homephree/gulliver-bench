// The list of a variant's changes (DESIGN.md §5.5): newest first, what each broke, Undo, and what
// the check finds wrong. All of it is the bench's answer to `changes`.

import { useEffect, useState } from "react";
import { call, type Changes as Listed } from "./bench";

export function Changes({
  variant,
  turn,
  onUndone,
  onGo,
  onGuide,
  onClose,
}: {
  variant: string;
  /// Counts the times the library has been read again, so the list is too.
  turn: number;
  onUndone: () => void;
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
