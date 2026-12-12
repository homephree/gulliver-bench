// The comparison of two versions (DESIGN.md §4.7): the list of what was added, removed and
// changed, and what the check finds wrong in one and not in the other. All of it is the bench's
// answer to `compare`; the picture's marks come with the picture.

import { useEffect, useState } from "react";
import { call, type Compared, type Detail, type Failure, type ThingCompared } from "./bench";
import { useEscape } from "./escape";
import { Said } from "./Said";

// Each way in which a thing differs: what it said before, struck out, and what it says now.
export function Details({ details }: { details: Detail[] }) {
  return (
    <>
      {details.map((detail) => (
        <div key={`${detail.what} ${detail.name}`} className="detail small">
          <span className="soft">{detail.name}</span>{" "}
          {detail.before.length > 0 && <del>{detail.before.join(", ")}</del>}{" "}
          {detail.after.length > 0 && <ins>{detail.after.join(", ")}</ins>}
        </div>
      ))}
    </>
  );
}

function Thing({ thing, onGo }: { thing: ThingCompared; onGo: () => void }) {
  return (
    <li className={thing.change}>
      <span className="change">{thing.change}</span>{" "}
      <a className="go-to" title="Go to it" onClick={onGo}>
        {thing.name || thing.id}
      </a>
      {thing.class && <span className="soft small"> {thing.class}</span>}
      <Details details={thing.details} />
    </li>
  );
}

function Failures({ title, failures }: { title: string; failures: Failure[] }) {
  if (failures.length === 0) return null;
  return (
    <>
      <h4>{title}</h4>
      {failures.map((failure, i) => (
        <p key={i} className="problem small">
          <strong>{failure.target}</strong> <Said text={failure.message} />
        </p>
      ))}
    </>
  );
}

export function Compare({
  from,
  to,
  turn,
  onGo,
  onGuide,
  onClose,
}: {
  from: string;
  to: string;
  /// Counts the times the library has been read again, so the comparison is too.
  turn: number;
  /// Goes to a thing that differs. One that was removed is in the version compared from.
  onGo: (target: string, id: string, removed: boolean) => void;
  onGuide: (topic: string) => void;
  onClose: () => void;
}) {
  const [compared, setCompared] = useState<Compared | null>(null);
  const [problem, setProblem] = useState("");
  useEffect(() => {
    setCompared(null);
    call<Compared>("compare", { from, to }).then(setCompared, (e) => setProblem(String(e)));
  }, [from, to, turn]);
  useEscape(onClose);
  const checks = compared?.checks;
  return (
    <div id="changes" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <section id="compared" className="sheet" aria-label="Comparison">
        <div className="head">
          <h2>
            <em>{to}</em> compared with <em>{from}</em>
          </h2>
          <span>
            <button
              className="help"
              title="How to: comparing"
              aria-label="The guide: comparing"
              onClick={() => onGuide("comparing")}
            >
              ?
            </button>
            <button className="close" title="Close" aria-label="Close" onClick={onClose}>
              ×
            </button>
          </span>
        </div>
        {problem && <p className="problem">{problem}</p>}
        {!compared && !problem && <p className="soft">Reading both…</p>}
        {compared?.targets.length === 0 && <p className="soft">They say the same.</p>}
        {compared?.targets.map((target) => (
          <section key={target.target}>
            <h3>{target.target.replace(":@", " ")}</h3>
            <ul>
              {target.things.map((thing) => (
                <Thing
                  key={thing.id}
                  thing={thing}
                  onGo={() => onGo(target.target, thing.id, thing.change === "removed")}
                />
              ))}
            </ul>
          </section>
        ))}
        {checks && (
          <>
            <h3>The check</h3>
            <Failures title={`Wrong only in ${to}`} failures={checks.only_to} />
            <Failures title={`Wrong only in ${from}`} failures={checks.only_from} />
            {checks.only_to.length + checks.only_from.length === 0 && (
              <p className="soft small">
                It finds nothing wrong in one that is not wrong in the other.
              </p>
            )}
            {checks.both > 0 && <p className="soft small">Wrong in both alike: {checks.both}.</p>}
          </>
        )}
      </section>
    </div>
  );
}
