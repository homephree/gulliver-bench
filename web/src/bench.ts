// The bridge to the bench, and the shapes of what it answers. The page holds no rules of its own:
// every fact it shows came from a command of the bench (DESIGN.md §8, rule 3).

import type { Command, ErrorKind } from "./answers";

const tauri = () => (window as any).__TAURI__;
/// Whether the page is in the program's own window, where a project can be chosen from the
/// computer's files.
export const inWindow = () => !!tauri();

/// Any command of the bench: Tauri's bridge in the window, HTTP under `gulliver-bench serve`. The
/// names there are come from the bench, as the type `Command`.
export async function call<T = unknown>(name: Command, args: object = {}): Promise<T> {
  if (tauri())
    return tauri()
      .core.invoke("call_command", { name, arguments: args })
      .catch((refused: unknown) => {
        throw Refusal.of(refused);
      });
  const response = await fetch("/call/" + name, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args),
  });
  if (!response.ok) throw await refusal(response);
  return response.json();
}

/// Why the bench turned a command away: its kind, which is what the page goes by, and its
/// sentence, which is what the page shows. Written out as text, it is the sentence.
export class Refusal extends Error {
  constructor(
    readonly kind: ErrorKind | null,
    why: string,
  ) {
    super(why);
  }

  /// Reads what the bench sent in place of an answer: its kind and its sentence.
  static of(sent: unknown): Refusal {
    const { kind, error } = (sent ?? {}) as { kind?: ErrorKind; error?: string };
    return new Refusal(kind ?? null, error ?? String(sent));
  }

  toString(): string {
    return this.message;
  }
}

/// Why the server turned a request away: what the bench sent, or the status when it sent nothing
/// that can be read.
async function refusal(response: Response): Promise<Refusal> {
  const text = await response.text();
  try {
    return Refusal.of(JSON.parse(text));
  } catch {
    return new Refusal(null, text || `${response.status} ${response.statusText}`);
  }
}

/// Asks the person to choose a project file, or a folder, from the computer's files, and gives its
/// path. Nothing if they chose none. Only in the program's own window.
export async function choose(what: "project" | "folder"): Promise<string | null> {
  return tauri().core.invoke("choose", { what });
}

/// Saves a picture as a file: where the person says in the window, and as a download in a browser.
export async function savePicture(name: string, svg: string): Promise<void> {
  if (tauri()) {
    await tauri().core.invoke("save_picture", { name, svg });
    return;
  }
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  link.download = name;
  link.click();
  URL.revokeObjectURL(link.href);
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
