// A text of the variant (DESIGN.md §6.2): Markdown that points at the model. The bench reads it,
// finds what each of its links and pictures points at, and gives it as HTML; this shows that,
// draws each picture by asking the bench for the view the HTML names, and says which thing was
// picked. Writing is a box of the file's own text, which the bench writes whole.

import { useEffect, useRef, useState } from "react";
import { call, type Document as Read, type Shown } from "./bench";

const WHOSE = { common: "common's", variant: "the shared variant's", mine: "yours" };
const CHANGE = { added: "new in this variant", changed: "differs from common's", removed: "" };

// Draws each picture of a text where the text names it: the bench is asked for the view, with
// exactly what the text's HTML says to ask.
function drawPictures(within: HTMLElement) {
  within.querySelectorAll<HTMLElement>("span.view[data-ask]").forEach((place) => {
    call<Shown>("view", JSON.parse(place.dataset.ask!)).then(
      (shown) => {
        // A view too large to draw says so, in the bench's words, where the picture would be.
        if (shown.kind === "tables" && shown.over) place.append(` ${shown.over.says}`);
        if (shown.kind !== "picture") return;
        const picture = document.createElement("span");
        picture.className = "drawn";
        picture.innerHTML = shown.svg;
        place.prepend(picture);
      },
      (problem) => place.append(` ${problem}`),
    );
  });
}

export function Document({
  variant,
  name,
  turn,
  link,
  onPick,
  onWritten,
  onClose,
  onGuide,
}: {
  variant: string;
  name: string;
  /// Counts the times the files have changed: the text is read again each time.
  turn: number;
  /// A link to the thing that is picked, as a text writes one. The bench says it.
  link: string | null;
  onPick: (target: string, id: string) => void;
  /// Called when the text has been written, with the variant it went into.
  onWritten: (variant: string) => void;
  onClose: () => void;
  onGuide: (topic: string) => void;
}) {
  const [read, setRead] = useState<Read | null>(null);
  const [problem, setProblem] = useState("");
  // The file's text while it is being written, and nothing while it is only read.
  const [writing, setWriting] = useState<string | null>(null);
  const shown = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    let stale = false;
    call<Read>("read-text", { variant, name }).then(
      (text) => {
        if (stale) return;
        setRead(text);
        setProblem("");
      },
      (e) => !stale && setProblem(String(e)),
    );
    return () => {
      stale = true;
    };
  }, [variant, name, turn]);
  useEffect(() => {
    if (shown.current) drawPictures(shown.current);
  }, [read?.html]);

  const save = () =>
    call<Read>("write-text", { variant, name, markdown: writing }).then(
      (text) => {
        setRead(text);
        setWriting(null);
        setProblem("");
        onWritten(text.variant);
      },
      (e) => setProblem(String(e)),
    );
  // Puts the link to the picked thing where the cursor is.
  const putLink = () => {
    const at = box.current;
    if (!at || !link || writing === null) return;
    setWriting(writing.slice(0, at.selectionStart) + link + writing.slice(at.selectionEnd));
  };
  const picked = (e: React.MouseEvent) => {
    const thing = (e.target as HTMLElement).closest<HTMLElement>("a.thing");
    if (thing?.dataset.thing) onPick(thing.dataset.target!, thing.dataset.thing);
  };

  return (
    <article id="document">
      <header>
        <h2>{read?.title ?? name}</h2>
        <span className="tools">
          {writing === null ? (
            <button id="write-text" disabled={!read} onClick={() => setWriting(read!.markdown)}>
              Write
            </button>
          ) : (
            <>
              <button
                id="link-to-this"
                disabled={!link}
                title={link ?? "Pick a thing, on the left or in the text, to link to it"}
                onClick={putLink}
              >
                Link to this
              </button>
              <button id="save-text" className="go" onClick={save}>
                Save
              </button>
              <button onClick={() => setWriting(null)}>Leave as it was</button>
            </>
          )}
          <a onClick={() => onGuide("texts")} title="How to: the text, and documents">
            ?
          </a>
          <button className="close" title="Close" aria-label="Close" onClick={onClose}>
            ×
          </button>
        </span>
      </header>
      {read && (
        <p className="soft small">
          <code>{read.file}</code>, {WHOSE[read.whose]}
          {read.change && `, ${CHANGE[read.change]}`}
          {read.made_from && `. Made from ${read.made_from}`}.
        </p>
      )}
      {problem && <p className="problem">{problem}</p>}
      {read?.problems.map((wrong, i) => (
        <p key={i} className="problem small">
          Line {wrong.line}: {wrong.says}
        </p>
      ))}
      {writing !== null && (
        <textarea
          ref={box}
          id="text-box"
          value={writing}
          spellCheck
          onChange={(e) => setWriting(e.target.value)}
        />
      )}
      {read && (
        <div
          ref={shown}
          className="prose"
          onClick={picked}
          dangerouslySetInnerHTML={{ __html: read.html }}
        />
      )}
    </article>
  );
}
