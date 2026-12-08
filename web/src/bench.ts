// The bridge to the bench, and the shapes of what it answers. The page holds no rules of its own:
// every fact it shows came from a command of the bench (DESIGN.md §8, rule 3).

import type { Command } from "./answers";

const tauri = () => (window as any).__TAURI__;
/// Whether the page is in the program's own window, where a project can be chosen from the
/// computer's files.
export const inWindow = () => !!tauri();

/// Any command of the bench: Tauri's bridge in the window, HTTP under `gulliver-bench serve`. The
/// names there are come from the bench, as the type `Command`.
export async function call<T = unknown>(name: Command, args: object = {}): Promise<T> {
  if (tauri()) return tauri().core.invoke("call_command", { name, arguments: args });
  const response = await fetch("/call/" + name, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args),
  });
  if (!response.ok) throw await refusal(response);
  return response.json();
}

/// Why the server turned a request away: its own words, or its status when it sent none.
async function refusal(response: Response): Promise<string> {
  const text = await response.text();
  try {
    return JSON.parse(text).error ?? text;
  } catch {
    return text || `${response.status} ${response.statusText}`;
  }
}

/// Asks the person for a project file and opens it. False if they chose none.
export async function chooseProject(): Promise<boolean> {
  return tauri().core.invoke("choose_project");
}

// The shapes of what the bench answers. They are in answers.ts, which tools/page-types.sh writes
// from the Rust structs the commands answer with; none is written by hand.
export type * from "./answers";

/// What is being looked at: a target, a view of it, and what the person has set about that view.
export interface Look {
  target: string;
  view: string;
  set: Record<string, string | boolean>;
  focus: string | null;
  shut: string[];
}
