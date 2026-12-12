// The list of a variant's changes (DESIGN.md §5.5): newest first, what each broke, Undo, Compact,
// and what the check finds wrong. All of it is the bench's answer to `changes`.

import { useEffect, useState } from "react";
import {
  call,
  type Changes as Listed,
  type Compacted,
  type Of,
  type Shared,
  type VariantSummary,
} from "./bench";
import { Adopt } from "./Adopt";
import { useEscape } from "./escape";
import { Said } from "./Said";

/// How many of the statements that differ are shown. The answer holds them all.
const DIFFERENCES_SHOWN = 12;

/// The words on the button that compacts each of a variant's two sets of files.
const COMPACT: Record<Of, { label: string; title: string }> = {
  mine: {
    label: "Compact your changes",
    title: "Replace your own changes with the fewest files that say the same",
  },
  shared: {
    label: "Compact the shared changes",
    title: "Replace the changes everyone reads with the fewest files that say the same",
  },
};

export function Changes({
  variant,
  summary,
  turn,
  onUndone,
  onAdopted,
  onShared,
  onCompacted,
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
  /// Called when the variant has been adopted into common, and is gone.
  onAdopted: () => void;
  /// Called when the person's changes have been shared, with the name they are shared under.
  onShared: (name: string) => void;
  /// Called when the variant's files have been compacted.
  onCompacted: () => void;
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
  useEscape(onClose);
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
  // Compacting: what the bench said of the last time it was asked.
  const [compacted, setCompacted] = useState<Compacted | null>(null);
  const compact = (of: Of) =>
    call<Compacted>("compact", { variant, of }).then(
      (answer) => {
        setProblem("");
        setCompacted(answer);
        if (answer.written) onCompacted();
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
            <button title="Take back your last change" disabled={!listed?.undo} onClick={undo}>
              Undo
            </button>
            {listed?.compact.map((of) => (
              <button
                key={of}
                id={`compact-${of}`}
                title={COMPACT[of].title}
                onClick={() => compact(of)}
              >
                {COMPACT[of].label}
              </button>
            ))}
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
        {problem && (
          <p className="problem">
            <Said text={problem} />
          </p>
        )}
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
        {compacted && (
          <section id="compacted">
            {compacted.written ? (
              <p className="soft small">
                Compacted: {compacted.replaced.length} files are now {compacted.files.length}, and
                say the same.{" "}
                <a onClick={() => onGuide("compacting")} title="How to: compacting">
                  ?
                </a>
              </p>
            ) : (
              <>
                <p className="problem">
                  Nothing was compacted: the new files would not say what the old ones do.{" "}
                  <a onClick={() => onGuide("compacting")} title="How to: compacting">
                    ?
                  </a>
                </p>
                <ul>
                  {compacted.differs.slice(0, DIFFERENCES_SHOWN).map((differs, i) => (
                    <li key={i} className="small">
                      <span className="soft">only {differs.only}:</span>{" "}
                      <code>{differs.subject}</code> <code>{differs.property}</code>{" "}
                      <code>{differs.value}</code>
                    </li>
                  ))}
                </ul>
                {compacted.differs.length > DIFFERENCES_SHOWN && (
                  <p className="soft small">
                    and {compacted.differs.length - DIFFERENCES_SHOWN} more.
                  </p>
                )}
              </>
            )}
          </section>
        )}
        {listed && changes.length === 0 && <p className="soft">No changes yet.</p>}
        <ol>
          {changes.map((change) => (
            <li key={change.file} className={change.broke.length ? "broke" : ""}>
              <strong>
                <Said text={change.what} />
              </strong>
              <div className="soft small" title={change.file}>
                {[change.who, change.when].filter(Boolean).join(", ")}{" "}
                <code>{change.file.split("/").pop()}</code>
                {change.mine && summary?.shared && (
                  <span className="unshared" title="Only you read this change until you share it">
                    yours, not shared yet
                  </span>
                )}
              </div>
              {change.broke.map((message, i) => (
                <p key={i} className="problem small">
                  <Said text={message} />
                </p>
              ))}
            </li>
          ))}
        </ol>
        {listed?.adopt && <Adopt variant={variant} onAdopted={onAdopted} onGuide={onGuide} />}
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
                  <strong>{failure.target}</strong> <Said text={failure.message} />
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
            {listed.texts.map((wrong, i) => (
              <p key={`text-${i}`} className="problem small text-problem">
                <code>{wrong.file}</code> line {wrong.line}: <Said text={wrong.says} />
              </p>
            ))}
            {listed.views.map((wrong, i) => (
              <p key={`view-${i}`} className="problem small view-problem">
                <code>{wrong.file}</code>: <Said text={wrong.says} />
              </p>
            ))}
          </>
        )}
      </section>
    </div>
  );
}
