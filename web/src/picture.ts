// The view on screen, as the bench answers it: asked for whenever what is looked at changes, or
// the library's files have. Only what the person has set is sent; the bench knows where each view
// starts.

import { useEffect, useState } from "react";
import {
  callInParts,
  type CatalogueView,
  type Look,
  type Part,
  type Select,
  type Shown,
} from "./bench";

/// What is drawn, and what was asked to get it: so the canvas knows a different picture, which it
/// fits to the pane, from the same one drawn again because a file changed, which it leaves where
/// the person put it.
export interface Drawn {
  of: string;
  shown: Shown | null;
  problem: string;
}

/// What `view` is asked to show what is looked at, but for the version: only what the person has
/// set. It is also what a saved view keeps.
export function asking(look: Look, view: CatalogueView | null): Record<string, unknown> {
  return {
    target: look.target,
    view: look.view,
    ...look.set,
    ...(view?.focus && look.focus ? { focus: look.focus } : {}),
    ...(look.shut ? { shut: look.shut } : {}),
    ...(look.filter ? { select: look.filter.select } : {}),
    ...(look.filter?.around ? { around: 1 } : {}),
  };
}

/// What is looked at, read back from what a saved view says `view` is to be asked: the other way
/// about from [`asking`].
export function lookOf(ask: Record<string, unknown>): Look {
  const { target, view, focus, shut, select, around, ...set } = ask;
  return {
    target: target as string,
    view: (view as string | undefined) ?? "",
    set: set as Look["set"],
    focus: (focus as string | undefined) ?? null,
    shut: (shut as string[] | undefined) ?? null,
    filter: select ? { select: select as Select, around: !!around } : null,
  };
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
    const takes = { ...asking(look, view), variant, ...(against ? { against } : {}) };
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
