// What the page reads of a project's library, and reads again when its files change: the list of
// schemas and models, what each holds, the variants, the texts, the saved views and the guide's
// topics. All of it
// is the bench's answer to a command; the page asks again whenever `stamp` changes.

import { useCallback, useEffect, useRef, useState } from "react";
import {
  call,
  type Contents,
  type Library as Listed,
  type SavedView,
  type SavedViews,
  type Stamp,
  type Texts,
  type TextSummary,
  type Topics,
  type TopicSummary,
  type Variants as Listing,
  type VariantSummary,
} from "./bench";

/// How often the page asks whether the library's files have changed.
const EVERY = 3000;

export function useReading(
  variant: string,
  setVariant: (name: string) => void,
  onProblem: (problem: string) => void,
) {
  const [library, setLibrary] = useState<Listed | null>(null);
  const [contents, setContents] = useState<Record<string, Contents | string>>({});
  const [variants, setVariants] = useState<VariantSummary[]>([]);
  const [texts, setTexts] = useState<TextSummary[]>([]);
  const [views, setViews] = useState<SavedView[]>([]);
  const [topics, setTopics] = useState<TopicSummary[]>([]);
  // Counts the times the library has been read: what depends on it is asked for again.
  const [turn, setTurn] = useState(0);
  const stamp = useRef<unknown>(null);

  // Everything the page shows, asked for again: at the start, and whenever the library's files
  // have changed.
  const read = useCallback(async () => {
    onProblem("");
    setTurn((now) => now + 1);
    call<Topics>("guide").then(
      (g) => setTopics(g.topics),
      () => {},
    );
    try {
      call<Listing>("variants").then(
        (v) => {
          setVariants(v.variants);
          // A variant that was on screen last time and is gone now: back to common.
          if (!v.variants.some((known) => known.name === variant)) setVariant("common");
        },
        () => {},
      );
      call<Texts>("texts", { variant }).then(
        (t) => setTexts(t.texts),
        () => setTexts([]),
      );
      call<SavedViews>("saved-views", { variant }).then(
        (v) => setViews(v.views),
        () => setViews([]),
      );
      const listed = await call<Listed>("library", { variant });
      setLibrary(listed);
      for (const id of listed.ids)
        call<Contents>("contents", { target: id.target, variant }).then(
          (c) => setContents((now) => ({ ...now, [id.target]: c })),
          (e) => setContents((now) => ({ ...now, [id.target]: String(e) })),
        );
    } catch (e) {
      onProblem(String(e));
    }
  }, [variant]);

  useEffect(() => {
    read();
  }, [read]);
  useEffect(() => {
    stamp.current = null;
    const tick = setInterval(async () => {
      try {
        const now = (await call<Stamp>("stamp", { variant })).stamp;
        if (stamp.current !== null && stamp.current !== now) read();
        stamp.current = now;
      } catch (e) {
        onProblem(String(e));
      }
    }, EVERY);
    return () => clearInterval(tick);
  }, [variant, read]);

  return { library, contents, variants, texts, views, topics, turn, read };
}
