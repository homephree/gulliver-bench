// The picture (DESIGN.md §5.1, §5.4). It arrives from the bench as SVG, already laid out; this pane puts it on the
// page, moves and scales it, marks what is selected, and says what was clicked. A matrix arrives as a grid of words.

import { useCallback, useEffect, useLayoutEffect, useRef } from "react";
import type { Grid, Picture } from "./bench";

function Matrix({ grid }: { grid: Grid }) {
  if (!grid.rows.length) return <p className="soft">Nothing here links to anything.</p>;
  return <>
    <p className="soft">Each cell: {grid.what}.</p>
    <table>
      <thead><tr><th />{grid.columns.map(c => <th key={c}>{c}</th>)}</tr></thead>
      <tbody>{grid.rows.map((r, i) => <tr key={r}><th>{r}</th>{grid.cells[i].map((c, j) => <td key={j} className={c ? "has" : ""}>{c}</td>)}</tr>)}</tbody>
    </table>
  </>;
}

export function Canvas({ shown, problem, waiting, chosen, fresh, onChoose, onToggle }: {
  shown: Picture | Grid | null; problem: string;
  /// Another picture has been asked for and has not come yet; the one shown stays until it does.
  waiting: boolean;
  chosen: string | null;
  /// Changes when what is shown is a different picture, so it is fitted to the pane; the same one redrawn stays put.
  fresh: string;
  onChoose: (id: string) => void; onToggle: (id: string) => void;
}) {
  const pane = useRef<HTMLDivElement>(null), stage = useRef<HTMLDivElement>(null);
  const at = useRef({ dx: 0, dy: 0, scale: 1 }), fitted = useRef("");
  const picture = shown?.kind === "picture" ? shown : null;

  const place = useCallback(() => {
    if (stage.current) stage.current.style.transform = `translate(${at.current.dx}px, ${at.current.dy}px) scale(${at.current.scale})`;
  }, []);
  const fit = useCallback(() => {
    const svg = stage.current?.querySelector("svg"), box = pane.current?.getBoundingClientRect();
    if (!svg || !box) return;
    const w = Number(svg.getAttribute("width")), h = Number(svg.getAttribute("height"));
    // The foot of the pane is kept clear for what the colours mean.
    const high = Math.max(box.height - 46, 100), scale = Math.min(box.width / w, high / h, 1.4) * 0.97;
    at.current = { scale, dx: (box.width - w * scale) / 2, dy: (high - h * scale) / 2 };
    place();
  }, [place]);

  // A new drawing is put on the page, then fitted if it is a different picture, or left where it was.
  useLayoutEffect(() => {
    if (!stage.current) return;
    stage.current.innerHTML = picture?.svg ?? "";
    if (picture && fitted.current !== fresh) { fit(); fitted.current = fresh; } else place();
  }, [picture?.svg, fresh, fit, place]);

  // What is selected is marked on the picture: it and its links lit, the rest dimmed.
  useLayoutEffect(() => {
    const root = stage.current;
    if (!root) return;
    const near = new Set<string>();
    root.querySelectorAll<SVGGElement>("g.link").forEach(g => {
      const touches = !!chosen && (g.dataset.from === chosen || g.dataset.to === chosen);
      g.classList.toggle("lit", touches); g.classList.toggle("dim", !!chosen && !touches);
      if (touches) { near.add(g.dataset.from!); near.add(g.dataset.to!); }
    });
    const there = !!chosen && !!root.querySelector(`[data-element="${CSS.escape(chosen)}"]`);
    root.querySelectorAll<SVGGElement>("g.box, g.container.thing").forEach(g => {
      const id = g.dataset.element!;
      g.classList.toggle("chosen", id === chosen);
      g.classList.toggle("dim", there && id !== chosen && !near.has(id));
    });
  }, [chosen, picture?.svg]);

  // Scrolling scales about the pointer; dragging the ground moves the picture.
  useEffect(() => {
    const el = pane.current!;
    let grip: { x: number; y: number } | null = null;
    const wheel = (e: WheelEvent) => {
      if ((e.target as Element).closest("#grid")) return;
      e.preventDefault();
      const box = el.getBoundingClientRect(), x = e.clientX - box.left, y = e.clientY - box.top, now = at.current;
      const next = Math.min(4, Math.max(0.03, now.scale * Math.exp(-e.deltaY * 0.002)));
      at.current = { scale: next, dx: x - (x - now.dx) * next / now.scale, dy: y - (y - now.dy) * next / now.scale };
      place();
    };
    const down = (e: PointerEvent) => {
      if ((e.target as Element).closest("g.box, g.container.thing, #grid, #key, #tools")) return;
      grip = { x: e.clientX - at.current.dx, y: e.clientY - at.current.dy }; el.classList.add("dragging");
    };
    const move = (e: PointerEvent) => { if (grip) { at.current = { ...at.current, dx: e.clientX - grip.x, dy: e.clientY - grip.y }; place(); } };
    const up = () => { grip = null; el.classList.remove("dragging"); };
    el.addEventListener("wheel", wheel, { passive: false }); el.addEventListener("pointerdown", down);
    window.addEventListener("pointermove", move); window.addEventListener("pointerup", up);
    return () => { el.removeEventListener("wheel", wheel); el.removeEventListener("pointerdown", down); window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", up); };
  }, [place]);

  const clicked = (e: React.MouseEvent) => (e.target as Element).closest<SVGGElement>("g.box, g.container")?.dataset.element;
  const groups = picture?.groups ?? [], containers = picture?.containers ?? [];
  return <div id="canvas" ref={pane}>
    <div id="stage" ref={stage} hidden={!picture}
      onClick={e => { const id = clicked(e); if (id && !groups.includes(id)) onChoose(id); }}
      onDoubleClick={e => { const id = clicked(e); if (id && (containers.includes(id) || groups.includes(id))) onToggle(id); }} />
    {picture && picture.key.length > 0 && <div id="key" aria-label="What the colours mean">{picture.key.map(k => <span key={k.name} title={k.name}><i style={{ background: k.fill, borderColor: k.line }} />{k.name}</span>)}</div>}
    {picture && <div id="tools"><span className="soft small">{picture.things} things, {picture.links} links</span><button title="Fit the picture to the pane" onClick={fit}>Fit</button></div>}
    {shown?.kind === "grid" && <div id="grid"><Matrix grid={shown} /></div>}
    {problem && <p className="problem">{problem}</p>}
    {waiting && <p className="soft waiting">Drawing…</p>}
  </div>;
}
