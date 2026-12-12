// The widths of the panes: the page's to set, the style sheet's to use, and kept from one time to
// the next.

import { useEffect, useRef } from "react";
import { useRemembered } from "./remembered";

export type Pane = "library" | "properties";

/// How narrow and how wide each pane may be dragged.
const LIMITS: Record<Pane, [number, number]> = { library: [180, 640], properties: [240, 760] };

/// Keeps the widths for one person in one project, and returns how to make a pane wider.
export function usePanes(scope: string) {
  const [widths, setWidths] = useRemembered(scope, "widths", { library: 290, properties: 340 });
  useEffect(() => {
    const style = document.documentElement.style;
    style.setProperty("--library", `${widths.library}px`);
    style.setProperty("--properties", `${widths.properties}px`);
  }, [widths]);
  return (pane: Pane, by: number) =>
    setWidths((now) => {
      const [least, most] = LIMITS[pane];
      return { ...now, [pane]: Math.max(least, Math.min(most, now[pane] + by)) };
    });
}

// The edge between two panes: dragging it makes one wider and the other narrower.
export function Splitter({ id, onDrag }: { id: string; onDrag: (by: number) => void }) {
  const held = useRef(false);
  return (
    <div
      id={id}
      className="splitter"
      role="separator"
      aria-orientation="vertical"
      title="Drag to make this pane wider or narrower"
      onPointerDown={(e) => {
        held.current = true;
        // The pointer is kept, so the drag goes on when it leaves this thin edge.
        e.currentTarget.setPointerCapture?.(e.pointerId);
      }}
      onPointerMove={(e) => held.current && onDrag(e.movementX)}
      onPointerUp={() => (held.current = false)}
      onPointerCancel={() => (held.current = false)}
    />
  );
}
