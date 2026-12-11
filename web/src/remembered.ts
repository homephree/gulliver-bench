// What the page keeps of how a person left it (DESIGN.md §12, B2a): what is folded, how wide the
// panes are, the view. It is kept by the window on this computer, for one project and one person,
// and never in the project: it is not a change, and nobody else should get it.

import { useCallback, useState } from "react";

const key = (scope: string, name: string) => `gulliver-bench/${scope}/${name}`;

function kept<T>(at: string, otherwise: T): T {
  try {
    const text = window.localStorage.getItem(at);
    return text === null ? otherwise : (JSON.parse(text) as T);
  } catch {
    // A window that may keep nothing, or something kept that cannot be read: start afresh.
    return otherwise;
  }
}

/// A state that is kept under a name, within a scope, and is there again the next time the page is
/// opened. It is used as `useState` is.
export function useRemembered<T>(
  scope: string,
  name: string,
  initial: T,
): [T, (next: T | ((now: T) => T)) => void] {
  const at = key(scope, name);
  const [value, setValue] = useState<T>(() => kept(at, initial));
  const set = useCallback(
    (next: T | ((now: T) => T)) =>
      setValue((now) => {
        const value = typeof next === "function" ? (next as (now: T) => T)(now) : next;
        try {
          window.localStorage.setItem(at, JSON.stringify(value));
        } catch {
          // Nothing can be kept here; the page still works, and forgets.
        }
        return value;
      }),
    [at],
  );
  return [value, set];
}

/// A project that was open here before: where its file is, and what it is called.
export type Recent = { file: string; title: string };

const RECENT = key("", "recent");

/// The projects that were open here lately, the last one first.
export function recentProjects(): Recent[] {
  return kept<Recent[]>(RECENT, []);
}

/// Notes that a project is open, so that the start page can offer it again.
export function noteRecent(project: Recent) {
  const others = recentProjects().filter((known) => known.file !== project.file);
  try {
    window.localStorage.setItem(RECENT, JSON.stringify([project, ...others].slice(0, 8)));
  } catch {
    // Nothing can be kept here; the start page then offers none.
  }
}

/// Forgets a project that was open here before: one that is not there any more.
export function forgetRecent(file: string) {
  try {
    const others = recentProjects().filter((known) => known.file !== file);
    window.localStorage.setItem(RECENT, JSON.stringify(others));
  } catch {
    // As above.
  }
}
