// The bridge to the bench, and the shapes of what it answers. The page holds no rules of its own:
// every fact it shows came from a command of the bench (DESIGN.md §8, rule 3).

const tauri = () => (window as any).__TAURI__;
/// Whether the page is in the program's own window, where a project can be chosen from the
/// computer's files.
export const inWindow = () => !!tauri();

/// Any row of the bench's command table: Tauri's bridge in the window, HTTP under `gulliver-bench
/// serve`.
export async function call<T = unknown>(name: string, args: object = {}): Promise<T> {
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

export interface Place {
  path: string;
  holds: string;
  there: boolean;
}
export interface Project {
  title: string;
  about: string;
  directory: string;
  person: string;
  variant: string;
  places: Place[];
}
export interface Id {
  kind: "schema" | "model";
  id: string;
  target: string;
  files: string[];
  schemas: string[];
}
export interface Library {
  ids: Id[];
  tests: string[];
  skipped: string[];
}
export interface Thing {
  id: string;
  short: string;
  name: string;
  class: string;
}
export interface Package {
  name: string;
  unpackaged: boolean;
  things: Thing[];
}
export interface Contents {
  target: string;
  kind: "schema" | "model";
  id: string;
  count: number;
  packages: Package[];
}
export interface Topic {
  name: string;
  title: string;
  about: string;
  projects: boolean;
  body?: string;
}

/// One of the things a person can set about a view. `tick` is on or off; otherwise it is one of
/// `choices`, and an `asked` control has more choices that come with the picture.
export interface Control {
  name: string;
  title: string;
  choices: [string, string][];
  tick: boolean;
  asked: boolean;
  starts: string | boolean;
}
export interface View {
  name: string;
  title: string;
  about: string;
  focus: boolean;
  grid: boolean;
  controls: Control[];
}
export interface Views {
  target: string;
  kind: "schema" | "model";
  views: View[];
}
export interface Key {
  name: string;
  fill: string;
  line: string;
}
export interface Picture {
  kind: "picture";
  target: string;
  view: string;
  title: string;
  svg: string;
  width: number;
  height: number;
  things: number;
  links: number;
  key: Key[];
  choices: Record<string, [string, string][]>;
  containers: string[];
  groups: string[];
}
export interface Grid {
  kind: "grid";
  target: string;
  view: string;
  title: string;
  rows: string[];
  columns: string[];
  cells: string[][];
  what: string;
}
/// Where something is said: the file, and whose it is (common's, a shared variant's, the person's
/// own).
export interface Said {
  file: string | null;
  where: string | null;
}
/// A class's property also says what it is for (`about`), how many it may have (`note`), the class
/// it comes from when it is inherited (`from`), and the class it refers to (`to`).
export interface Property extends Said {
  name: string;
  value: string;
  about?: string | null;
  note?: string | null;
  from?: string | null;
  to?: { id: string; label: string } | null;
}
export interface Linked extends Said {
  name: string;
  id: string;
  label: string;
  kind: string | null;
}
export interface Selected {
  target: string;
  kind: string;
  id: string;
  short: string;
  name: string;
  class: { id: string; name: string; target: string | null } | null;
  package: string | null;
  about: string | null;
  files: string[];
  properties: Property[];
  out: Linked[];
  in: Linked[];
  around: string;
}
/// What is being looked at: a target, a view of it, and what the person has set about that view.
export interface Look {
  target: string;
  view: string;
  set: Record<string, string | boolean>;
  focus: string | null;
  shut: string[];
}
