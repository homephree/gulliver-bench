// The bridge to the bench, and the shapes of what it answers. The page holds no rules of its own: every fact it
// shows came from a command of the bench (DESIGN.md §8, rule 3).

const tauri = () => (window as any).__TAURI__;
/// Whether the page is in the program's own window, where a project can be chosen from the computer's files.
export const inWindow = () => !!tauri();

/// Any row of the bench's command table: Tauri's bridge in the window, HTTP under `gulliver-bench serve`.
export async function call<T = unknown>(name: string, args: object = {}): Promise<T> {
  if (tauri()) return tauri().core.invoke("call_command", { name, arguments: args });
  const answer = await (await fetch("/call/" + name, { method: "POST", body: JSON.stringify(args) })).json();
  if ("error" in answer) throw answer.error;
  return answer.ok;
}

/// Asks the person for a project file and opens it. False if they chose none.
export async function chooseProject(): Promise<boolean> {
  return tauri().core.invoke("choose_project");
}

export interface Place { path: string; holds: string; there: boolean }
export interface Project { title: string; about: string; directory: string; person: string; variant: string; places: Place[] }
export interface Id { kind: "schema" | "model"; id: string; target: string; files: string[]; schemas: string[] }
export interface Library { ids: Id[]; tests: string[]; skipped: string[] }
export interface Thing { id: string; short: string; name: string; class: string }
export interface Package { name: string; unpackaged: boolean; things: Thing[] }
export interface Contents { target: string; kind: "schema" | "model"; id: string; count: number; packages: Package[] }
export interface Topic { name: string; title: string; about: string; projects: boolean; body?: string }
