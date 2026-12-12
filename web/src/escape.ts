// Escape closes what is open over the page: the guide, the list of changes, the comparison. Where
// one is open over another, as the guide is when it is asked for from a sheet, it closes the one
// on top and leaves the other.

import { useEffect, useRef } from "react";

/// What is open over the page, each by how to close it, the one on top last.
const open: (() => void)[] = [];

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !e.defaultPrevented) open.at(-1)?.();
});

/// Has Escape close what calls this, for as long as it is on the page.
export function useEscape(onClose: () => void) {
  const latest = useRef(onClose);
  latest.current = onClose;
  useEffect(() => {
    const close = () => latest.current();
    open.push(close);
    return () => {
      open.splice(open.indexOf(close), 1);
    };
  }, []);
}
