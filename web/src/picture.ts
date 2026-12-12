// The view on screen, as the bench answers it: asked for whenever what is looked at changes, or
// the library's files have. Only what the person has set is sent; the bench knows where each view
// starts.

import { useEffect, useState } from "react";
import { callInParts, type CatalogueView, type Look, type Part, type Shown } from "./bench";

/// What is drawn, and what was asked to get it: so the canvas knows a different picture, which it
/// fits to the pane, from the same one drawn again because a file changed, which it leaves where
/// the person put it.
export interface Drawn {
  of: string;
  shown: Shown | null;
  problem: string;
}

export function usePicture(
  look: Look | null,
  view: CatalogueView | null,
  variant: string,
  against: string,
  turn: number,
) {
  const [drawn, setDrawn] = useState<Drawn | null>(null);
  const asked = look ? JSON.stringify(look) : "";
  useEffect(() => {
    if (!look) {
      setDrawn(null);
      return;
    }
    let stale = false;
    const takes = {
      target: look.target,
      variant,
      view: look.view,
      ...(against ? { against } : {}),
      ...look.set,
      ...(view?.focus && look.focus ? { focus: look.focus } : {}),
      ...(look.shut ? { shut: look.shut } : {}),
      ...(look.filter ? { select: look.filter.select } : {}),
      ...(look.filter?.around ? { around: 1 } : {}),
    };
    // A text arrives in reading order, section by section, and is drawn as it does. Anything
    // else arrives whole.
    let shown: Shown | null = null;
    const arrived = (part: Part) => {
      if (stale) return;
      if (part.part === "whole") shown = part.answer as Shown;
      if (part.part === "begin") shown = part.answer;
      if (part.part === "section" && shown?.kind === "words")
        shown = { ...shown, sections: [...shown.sections, part.section] };
      if (part.part !== "end") setDrawn({ of: asked, shown, problem: "" });
    };
    callInParts("view", takes, arrived).catch((e) => {
      if (!stale) setDrawn({ of: asked, shown: null, problem: String(e) });
    });
    return () => {
      stale = true;
    };
  }, [asked, turn, variant, against]);
  return { drawn, asked };
}
