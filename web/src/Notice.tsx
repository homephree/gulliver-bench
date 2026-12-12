// The line at the foot of the window that says what the page last did for the person.

import type { Changed } from "./bench";
import { Said } from "./Said";

// What the page last did for the person, said in a line at the foot of the window: a change and
// what the check says of it, something larger that was done, or why a change was not made.
export type Notice =
  | { kind: "changed"; changed: Changed }
  | { kind: "done"; says: string }
  | { kind: "refused"; why: string };

// The line at the foot of the window that says what was last done.
export function Noticed({
  notice,
  onGo,
  onClose,
}: {
  notice: Notice;
  onGo: (target: string, id: string) => void;
  onClose: () => void;
}) {
  const wrong =
    notice.kind === "refused" || (notice.kind === "changed" && notice.changed.broke.length > 0);
  return (
    <div id="made" className={wrong ? "problem" : ""}>
      <button className="close" title="Close" aria-label="Close" onClick={onClose}>
        ×
      </button>
      {notice.kind === "refused" && <Said text={notice.why} />}
      {notice.kind === "done" && notice.says}
      {notice.kind === "changed" && (
        <>
          Changed: <Said text={notice.changed.what} />.
          {notice.changed.moved && (
            <>
              {" "}
              It went into your variant <strong>{notice.changed.variant}</strong>, which is now on
              screen. Common is as it was.
            </>
          )}
          {notice.changed.elsewhere.length > 0 && (
            <>
              {" "}
              The variant <strong>{notice.changed.elsewhere.join(", ")}</strong> has an element of
              that id too: adopted together they would be one element. Rename this one to keep them
              apart.
            </>
          )}
          {notice.changed.broke.map((failure, i) => (
            <div key={i}>
              The check now says: <strong>{failure.target}</strong> <Said text={failure.message} />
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
            </div>
          ))}
        </>
      )}
    </div>
  );
}
