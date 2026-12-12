// The picture (DESIGN.md §5.1, §5.4). It arrives from the bench as SVG, already laid out; this pane
// puts it on the page, moves and scales it, marks what is selected, and says what was clicked. A
// matrix arrives as a grid of words, and the text and the table as words too (Words.tsx).

import { useCallback, useEffect, useLayoutEffect, useRef } from "react";
import { savePicture, type Cell, type Grid, type Shown } from "./bench";
import { Sign, Tables, Words } from "./Words";

// How much more a pinch scales the picture than the fingers move: 1 is as far as they move. And the
// most one turn of a mouse wheel may count for, so that a notch is a step and not a leap.
const PINCH = 1.5,
  NOTCH = 24;
// A pinch as WebKit tells of it.
type Gesture = Event & { scale: number; clientX: number; clientY: number };
const GESTURES = ["gesturestart", "gesturechange", "gestureend"];

// One cell of the matrix, with what became of it as the answer says: a sign where the difference
// is shown by signs, and where it is shown in full what the cell said before, struck out.
function GridCell({ cell, signed }: { cell: Cell; signed: boolean }) {
  const has = cell.says || cell.was ? "has" : "";
  return (
    <td className={`${has} ${cell.change ?? ""}`}>
      {cell.was && <del>{cell.was}</del>} {cell.says}
      {signed && <Sign mark={cell.change} />}
    </td>
  );
}

function Matrix({ grid }: { grid: Grid }) {
  const signed = grid.versions.against?.marking === "signs";
  if (!grid.rows.length) return <p className="soft">Nothing here links to anything.</p>;
  return (
    <>
      <p className="soft">Each cell: {grid.what}.</p>
      <table>
        <thead>
          <tr>
            <th />
            {grid.columns.map((c) => (
              <th key={c}>{c}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {grid.rows.map((r, i) => (
            <tr key={r}>
              <th>{r}</th>
              {grid.cells[i].map((cell, j) => (
                <GridCell key={j} cell={cell} signed={signed} />
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}

export function Canvas({
  shown,
  problem,
  waiting,
  chosen,
  fresh,
  onChoose,
  onToggle,
  onAll,
  onFilter,
}: {
  shown: Shown | null;
  problem: string;
  /// Another picture has been asked for and has not come yet; the one shown stays until it does.
  waiting: boolean;
  chosen: string | null;
  /// Changes when what is shown is a different picture, so it is fitted to the pane; the same one
  /// redrawn stays put.
  fresh: string;
  onChoose: (id: string) => void;
  onToggle: (id: string) => void;
  /// Asks for all of a picture that was folded or listed for its size.
  onAll: () => void;
  /// Sets a filter on the view. Null when it has one.
  onFilter: (() => void) | null;
}) {
  const pane = useRef<HTMLDivElement>(null),
    stage = useRef<HTMLDivElement>(null);
  const at = useRef({ dx: 0, dy: 0, scale: 1 }),
    fitted = useRef("");
  const picture = shown?.kind === "picture" ? shown : null;
  const over = shown?.kind === "picture" || shown?.kind === "tables" ? shown.over : null;

  const place = useCallback(() => {
    if (stage.current)
      stage.current.style.transform = `translate(${at.current.dx}px, ${at.current.dy}px) scale(${at.current.scale})`;
  }, []);
  const fit = useCallback(() => {
    const svg = stage.current?.querySelector("svg"),
      box = pane.current?.getBoundingClientRect();
    if (!svg || !box) return;
    const w = Number(svg.getAttribute("width")),
      h = Number(svg.getAttribute("height"));
    // The foot of the pane is kept clear for what the colours mean, and its head for the line
    // that says a picture was folded, when there is one.
    const line = pane.current?.querySelector<HTMLElement>("#over");
    const head = line ? line.offsetHeight + 16 : 0;
    const high = Math.max(box.height - 46 - head, 100),
      scale = Math.min(box.width / w, high / h, 1.4) * 0.97;
    at.current = { scale, dx: (box.width - w * scale) / 2, dy: head + (high - h * scale) / 2 };
    place();
  }, [place]);

  // A new drawing is put on the page, then fitted if it is a different picture, or left where it
  // was.
  useLayoutEffect(() => {
    if (!stage.current) return;
    stage.current.innerHTML = picture?.svg ?? "";
    if (picture && fitted.current !== fresh) {
      fit();
      fitted.current = fresh;
    } else place();
  }, [picture?.svg, fresh, fit, place]);

  // What is selected is marked on the picture: it and its links lit, the rest dimmed.
  useLayoutEffect(() => {
    const root = stage.current;
    if (!root) return;
    const near = new Set<string>();
    root.querySelectorAll<SVGGElement>("g.link").forEach((g) => {
      const touches = !!chosen && (g.dataset.from === chosen || g.dataset.to === chosen);
      g.classList.toggle("lit", touches);
      g.classList.toggle("dim", !!chosen && !touches);
      if (touches) {
        near.add(g.dataset.from!);
        near.add(g.dataset.to!);
      }
    });
    const there = !!chosen && !!root.querySelector(`[data-element="${CSS.escape(chosen)}"]`);
    root.querySelectorAll<SVGGElement>("g.box, g.container.thing").forEach((g) => {
      const id = g.dataset.element!;
      g.classList.toggle("chosen", id === chosen);
      g.classList.toggle("dim", there && id !== chosen && !near.has(id));
    });
  }, [chosen, picture?.svg]);

  // Words scroll to what is selected, so that going to a thing shows it.
  useEffect(() => {
    if (!chosen || picture) return;
    const at = pane.current?.querySelector(`[data-thing="${CSS.escape(chosen)}"], tr.on`);
    at?.scrollIntoView({ block: "nearest" });
  }, [chosen, shown]);

  // Sliding two fingers moves the picture, and so does dragging the ground; a pinch scales it about
  // the pointer. A mouse wheel moves it up and down, and scales it while Ctrl or ⌘ is held.
  useEffect(() => {
    const el = pane.current!;
    let grip: { x: number; y: number } | null = null,
      pinched = 1;
    // Scale the picture, keeping what is under the pointer under it.
    const zoom = (clientX: number, clientY: number, scale: number) => {
      const box = el.getBoundingClientRect(),
        x = clientX - box.left,
        y = clientY - box.top,
        now = at.current;
      const next = Math.min(4, Math.max(0.03, scale));
      at.current = {
        scale: next,
        dx: x - ((x - now.dx) * next) / now.scale,
        dy: y - ((y - now.dy) * next) / now.scale,
      };
      place();
    };
    const wheel = (e: WheelEvent) => {
      if ((e.target as Element).closest("#grid")) return;
      e.preventDefault();
      const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? el.clientHeight : 1;
      if (e.ctrlKey || e.metaKey) {
        // Chromium and Firefox tell of a pinch this way, a hundred to each natural step of scale.
        const turn = Math.max(-NOTCH, Math.min(NOTCH, e.deltaY * unit));
        zoom(e.clientX, e.clientY, at.current.scale * Math.exp((-turn * PINCH) / 100));
      } else {
        at.current = {
          ...at.current,
          dx: at.current.dx - e.deltaX * unit,
          dy: at.current.dy - e.deltaY * unit,
        };
        place();
      }
    };
    // WebKit, which is the desktop window on a Mac, tells of a pinch as a gesture: how far apart
    // the fingers are now, against where they began.
    const gesture = (e: Event) => {
      if ((e.target as Element).closest("#grid")) return;
      e.preventDefault();
      const g = e as Gesture;
      if (e.type === "gesturestart") pinched = at.current.scale;
      else zoom(g.clientX, g.clientY, pinched * Math.pow(g.scale, PINCH));
    };
    const down = (e: PointerEvent) => {
      if ((e.target as Element).closest("g.box, g.container.thing, #grid, #key, #tools")) return;
      grip = { x: e.clientX - at.current.dx, y: e.clientY - at.current.dy };
      el.classList.add("dragging");
    };
    const move = (e: PointerEvent) => {
      if (grip) {
        at.current = { ...at.current, dx: e.clientX - grip.x, dy: e.clientY - grip.y };
        place();
      }
    };
    const up = () => {
      grip = null;
      el.classList.remove("dragging");
    };
    el.addEventListener("wheel", wheel, { passive: false });
    el.addEventListener("pointerdown", down);
    GESTURES.forEach((name) => el.addEventListener(name, gesture));
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    return () => {
      el.removeEventListener("wheel", wheel);
      el.removeEventListener("pointerdown", down);
      GESTURES.forEach((name) => el.removeEventListener(name, gesture));
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
  }, [place]);

  const clicked = (e: React.MouseEvent) =>
    (e.target as Element).closest<SVGGElement>("g.box, g.container")?.dataset.element;
  const groups = picture?.groups ?? [],
    containers = picture?.containers ?? [];
  return (
    <div id="canvas" ref={pane}>
      <div
        id="stage"
        ref={stage}
        hidden={!picture}
        onClick={(e) => {
          const id = clicked(e);
          if (id && !groups.includes(id)) onChoose(id);
        }}
        onDoubleClick={(e) => {
          const id = clicked(e);
          if (id && (containers.includes(id) || groups.includes(id))) onToggle(id);
        }}
      />
      {picture && picture.key.length > 0 && (
        <div id="key" aria-label="What the colours mean">
          {picture.key.map((k) => (
            <span key={k.name} title={k.name}>
              <i style={{ background: k.fill, borderColor: k.line }} />
              {k.name}
            </span>
          ))}
        </div>
      )}
      {picture && (
        <div id="tools">
          <span className="soft small">
            {picture.things} things, {picture.links} links
          </span>
          <button
            id="save-picture"
            title="Save this picture as an SVG file"
            onClick={() => savePicture(`${picture.title}.svg`, picture.svg)}
          >
            Save picture
          </button>
          <button title="Fit the picture to the pane" onClick={fit}>
            Fit
          </button>
        </div>
      )}
      {shown?.kind === "grid" && (
        <div id="grid">
          <Matrix grid={shown} />
        </div>
      )}
      {shown?.kind === "words" && (
        <div id="grid">
          <Words text={shown} chosen={chosen} onChoose={onChoose} />
        </div>
      )}
      {shown?.kind === "tables" && (
        <div id="grid" className={over ? "under-a-line" : undefined}>
          <Tables tables={shown} chosen={chosen} onChoose={onChoose} />
        </div>
      )}
      {over && (
        <p id="over" className={over.kept}>
          {over.says}{" "}
          <button id="draw-all" title="Draw every thing and every link" onClick={onAll}>
            Draw all of it
          </button>{" "}
          {onFilter && (
            <button id="filter-it" title="Show only some of the things" onClick={onFilter}>
              Filter…
            </button>
          )}
        </p>
      )}
      {problem && <p className="problem">{problem}</p>}
      {waiting && <p className="soft waiting">Drawing…</p>}
    </div>
  );
}
