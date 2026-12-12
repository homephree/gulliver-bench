// Where the person has been, and going back and forward along it, as a browser does.

import { useCallback, useEffect, useState } from "react";

/// Somewhere a person has been: a schema or model, and what was selected in it.
export interface Place {
  target: string | null;
  chosen: string | null;
}
const same = (a: Place, b: Place) => a.target === b.target && a.chosen === b.chosen;

/// Keeps the trail. `here` is where the person now is; `goTo` takes them to a place on the trail.
export function useTrail(here: Place, goTo: (place: Place) => void) {
  const [trail, setTrail] = useState<{ places: Place[]; at: number }>({
    places: [{ target: null, chosen: null }],
    at: 0,
  });
  // Each new place is added after where the person now is; going back and forward moves along
  // the trail, and adds nothing.
  useEffect(() => {
    setTrail((now) =>
      same(now.places[now.at], here)
        ? now
        : { places: [...now.places.slice(0, now.at + 1), here], at: now.at + 1 },
    );
  }, [here.target, here.chosen]);
  const step = useCallback(
    (by: number) => {
      const to = trail.places[trail.at + by];
      if (!to) return;
      setTrail({ ...trail, at: trail.at + by });
      goTo(to);
    },
    [trail, goTo],
  );
  useEffect(() => {
    const keyed = (e: KeyboardEvent) => {
      const back = (e.metaKey && e.key === "[") || (e.altKey && e.key === "ArrowLeft");
      const forward = (e.metaKey && e.key === "]") || (e.altKey && e.key === "ArrowRight");
      if (!back && !forward) return;
      e.preventDefault();
      step(back ? -1 : 1);
    };
    window.addEventListener("keydown", keyed);
    return () => window.removeEventListener("keydown", keyed);
  }, [step]);
  return { step, canBack: trail.at > 0, canForward: trail.at < trail.places.length - 1 };
}
