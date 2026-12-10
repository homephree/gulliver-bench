// Find (DESIGN.md §12, B2a): a box that finds any class or element on the library by part of its
// name or id, and goes to it. What is found, and in what order, is the bench's answer to `find`.

import { useEffect, useRef, useState } from "react";
import { call, type Found, type Hit } from "./bench";

export function Find({
  variant,
  onGo,
}: {
  variant: string;
  onGo: (target: string, id: string) => void;
}) {
  const [text, setText] = useState("");
  const [found, setFound] = useState<Found | null>(null);
  const [at, setAt] = useState(0);
  const box = useRef<HTMLInputElement>(null);

  // Asked a moment after the typing stops, and only the last answer is kept.
  useEffect(() => {
    if (!text.trim()) {
      setFound(null);
      return;
    }
    let stale = false;
    const wait = setTimeout(() => {
      call<Found>("find", { text, variant }).then(
        (answer) => {
          if (stale) return;
          setFound(answer);
          setAt(0);
        },
        () => {},
      );
    }, 180);
    return () => {
      stale = true;
      clearTimeout(wait);
    };
  }, [text, variant]);

  // `/` anywhere but in a box puts the cursor here.
  useEffect(() => {
    const slash = (e: KeyboardEvent) => {
      const typing = (e.target as Element).closest("input, textarea, select");
      if (e.key === "/" && !typing) {
        e.preventDefault();
        box.current?.focus();
      }
    };
    window.addEventListener("keydown", slash);
    return () => window.removeEventListener("keydown", slash);
  }, []);

  const go = (hit: Hit) => {
    onGo(hit.target, hit.thing.id);
    setText("");
    box.current?.blur();
  };
  const hits = found?.hits ?? [];
  const keyed = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown") setAt(Math.min(at + 1, hits.length - 1));
    else if (e.key === "ArrowUp") setAt(Math.max(at - 1, 0));
    else if (e.key === "Enter" && hits[at]) go(hits[at]);
    else if (e.key === "Escape") setText("");
    else return;
    e.preventDefault();
  };
  return (
    <span id="find">
      <input
        ref={box}
        type="search"
        value={text}
        placeholder="Find"
        title="Find a class or an element anywhere on the library, by part of its name or id ( / )"
        aria-label="Find"
        spellCheck={false}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={keyed}
      />
      {found && text.trim() && (
        <ul id="found" role="listbox">
          {hits.length === 0 && <li className="soft">Nothing is called that.</li>}
          {hits.map((hit, i) => (
            <li
              key={hit.target + hit.thing.id}
              role="option"
              aria-selected={i === at}
              className={i === at ? "on" : ""}
              onMouseEnter={() => setAt(i)}
              onMouseDown={(e) => {
                e.preventDefault();
                go(hit);
              }}
            >
              <strong>{hit.thing.name}</strong> <span className="soft">{hit.thing.class}</span>
              <div className="soft small">
                {hit.target.replace(":@", " ")} · {hit.package}
              </div>
            </li>
          ))}
          {found.more && <li className="soft small">There are more. Type more to narrow it.</li>}
        </ul>
      )}
    </span>
  );
}
