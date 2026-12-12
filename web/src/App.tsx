// Gulliver Bench's page (DESIGN.md §8): the start page until a project is open, then the project,
// which Workspace.tsx shows.

import { useCallback, useEffect, useState } from "react";
import { call, Refusal, type ProjectSummary } from "./bench";
import { noteRecent } from "./remembered";
import { Start } from "./Start";
import { Workspace } from "./Workspace";

// The page: the start page until a project is open, then the project. Opening another project
// begins the project's part afresh, so nothing of the last one is left on screen.
export function App() {
  const [project, setProject] = useState<ProjectSummary | null>(null);
  const [problem, setProblem] = useState("");
  const [started, setStarted] = useState(false);
  // The start page, asked for while a project is open: to open another, or make one.
  const [starting, setStarting] = useState(false);
  const read = useCallback(async () => {
    try {
      const open = await call<ProjectSummary>("project");
      noteRecent({ file: open.file, title: open.title });
      setProject(open);
      setProblem("");
    } catch (e) {
      setProject(null);
      const none = e instanceof Refusal && e.kind === "no-project";
      setProblem(none ? "" : String(e));
    }
    setStarted(true);
    setStarting(false);
  }, []);
  useEffect(() => {
    read();
  }, [read]);
  if (!started) return null;
  if (!project || starting)
    return (
      <Start
        problem={problem}
        onOpened={read}
        onClose={project ? () => setStarting(false) : undefined}
      />
    );
  return (
    <Workspace
      key={`${project.file}|${project.person}`}
      project={project}
      onStart={() => setStarting(true)}
    />
  );
}
