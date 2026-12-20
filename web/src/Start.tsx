// The page before a project is open, and the way to another one (DESIGN.md §3): open a project, or
// make one of a folder. What a folder holds, and which library entries would select it, are the
// bench's answer to `survey`; this draws them as ticks and sends what is ticked to `new-project`.

import { useState } from "react";
import { call, choose, inWindow, type Made, type Survey } from "./bench";
import { forgetRecent, recentProjects } from "./remembered";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

// A path, typed, or chosen from the computer's files where the page is in the program's window.
function Path({
  id,
  value,
  what,
  placeholder,
  onChange,
}: {
  id: string;
  value: string;
  what: "project" | "folder";
  placeholder: string;
  onChange: (path: string) => void;
}) {
  return (
    <span className="path">
      <input
        id={id}
        value={value}
        placeholder={placeholder}
        spellCheck={false}
        onChange={(e) => onChange(e.target.value)}
      />
      {inWindow() && (
        <button
          onClick={async () => {
            const picked = await choose(what);
            if (picked) onChange(picked);
          }}
        >
          Choose…
        </button>
      )}
    </span>
  );
}

function NewProject({ onOpened }: { onOpened: () => void }) {
  const [folder, setFolder] = useState("");
  const [survey, setSurvey] = useState<Survey | null>(null);
  const [left, setLeft] = useState<Set<string>>(new Set());
  const [others, setOthers] = useState("");
  const [title, setTitle] = useState("");
  const [about, setAbout] = useState("");
  const [problem, setProblem] = useState("");

  const look = async (at: string) => {
    setFolder(at);
    setSurvey(null);
    setProblem("");
    if (!at.trim()) return;
    try {
      setSurvey(await call<Survey>("survey", { folder: at }));
      setLeft(new Set());
    } catch (e) {
      setProblem(String(e));
    }
  };
  const open = async (project: string) => {
    try {
      await call("open", { project });
      onOpened();
    } catch (e) {
      setProblem(String(e));
    }
  };
  const make = async () => {
    if (!survey) return;
    const added = others
      .split("\n")
      .map((line) => line.trim())
      .filter(Boolean);
    const ticked = survey.entries.filter((e) => !left.has(e.entry)).map((e) => e.entry);
    try {
      await call<Made>("new-project", {
        folder: survey.folder,
        title,
        about,
        ...(survey.library ? {} : { library: [...added, ...ticked] }),
      });
      onOpened();
    } catch (e) {
      setProblem(String(e));
    }
  };
  const toggle = (entry: string) =>
    setLeft((now) => {
      const next = new Set(now);
      if (!next.delete(entry)) next.add(entry);
      return next;
    });

  return (
    <section id="new-project">
      <h2>New project</h2>
      <p className="soft">
        Of a folder you have, or a folder that is not there yet. The bench writes two small files in
        it and changes nothing else.
      </p>
      <label>
        Folder
        <Path
          id="new-folder"
          value={folder}
          what="folder"
          placeholder="The folder, by its whole path"
          onChange={setFolder}
        />
      </label>
      <button id="look-at-folder" disabled={!folder.trim()} onClick={() => look(folder)}>
        Look at it
      </button>
      {survey?.project && (
        <p>
          This folder is a project already.{" "}
          <button className="go" onClick={() => open(survey.project!)}>
            Open it
          </button>
        </p>
      )}
      {survey && !survey.project && (
        <>
          {!survey.there && <p className="soft">This folder is not there yet. It will be made.</p>}
          {survey.library ? (
            <p>
              It has a library file, <code>gulliver.yaml</code>, which says what the library is. The
              project will use it as it stands.
            </p>
          ) : (
            <>
              <h3>The library</h3>
              {survey.entries.length === 0 ? (
                <p className="soft">No schemas or models were found in this folder.</p>
              ) : (
                <ul className="entries">
                  {survey.entries.map((e) => (
                    <li key={e.entry}>
                      <label>
                        <input
                          type="checkbox"
                          checked={!left.has(e.entry)}
                          onChange={() => toggle(e.entry)}
                        />{" "}
                        <code>{e.entry}</code>{" "}
                        <span className="soft">{plural(e.files, `${e.kind} file`)}</span>
                      </label>
                    </li>
                  ))}
                </ul>
              )}
              {survey.ids.length > 0 && (
                <p className="soft small">
                  Together they hold {survey.ids.map((id) => `the ${id.kind} ${id.id}`).join(", ")}.
                </p>
              )}
              {survey.wanted.length > 0 && (
                <p className="problem">
                  The models here are written against{" "}
                  {survey.wanted.map((id) => `the schema ${id}`).join(" and ")}, which{" "}
                  {survey.wanted.length === 1 ? "is" : "are"} not in this folder. Add below where{" "}
                  {survey.wanted.length === 1 ? "it is" : "they are"} kept.
                </p>
              )}
              {survey.skipped.map((line, i) => (
                <p key={i} className="problem small">
                  {line}
                </p>
              ))}
              <label>
                Other places to read from, one a line: a file, a folder or a glob, from the folder
                or in full. They are read first.
                <textarea
                  id="new-others"
                  rows={2}
                  value={others}
                  spellCheck={false}
                  placeholder="../phase/schemas/core/*.schema.yaml"
                  onChange={(e) => setOthers(e.target.value)}
                />
              </label>
            </>
          )}
          <label>
            Title
            <input
              id="new-title"
              value={title}
              placeholder="The folder's name, if left empty"
              onChange={(e) => setTitle(e.target.value)}
            />
          </label>
          <label>
            What it is about
            <input id="new-about" value={about} onChange={(e) => setAbout(e.target.value)} />
          </label>
          <button id="make-project" className="go" onClick={make}>
            Make the project
          </button>
        </>
      )}
      {problem && <p className="problem">{problem}</p>}
    </section>
  );
}

export function Start({
  problem,
  onOpened,
  onClose,
}: {
  /// Why the project the bench was started on could not be opened.
  problem: string;
  onOpened: () => void;
  /// Where a project is open already: the way back to it.
  onClose?: () => void;
}) {
  const [path, setPath] = useState("");
  const [refused, setRefused] = useState("");
  const [recent, setRecent] = useState(recentProjects);
  const forget = (file: string) => {
    forgetRecent(file);
    setRecent(recentProjects());
  };
  const open = async (project: string) => {
    try {
      await call("open", { project });
      onOpened();
    } catch (e) {
      setRefused(String(e));
    }
  };
  return (
    <main id="open">
      {onClose && (
        <button
          className="close"
          title="Back to the open project"
          aria-label="Close"
          onClick={onClose}
        >
          ×
        </button>
      )}
      <h1>Gulliver Bench</h1>
      <section id="open-project">
        <h2>Open a project</h2>
        <p className="soft">
          A project is a folder with a project file, <code>bench.yaml</code>, in it.
        </p>
        <label>
          Project file, or its folder
          <Path
            id="open-path"
            value={path}
            what="project"
            placeholder="A bench.yaml or its folder, by its whole path"
            onChange={setPath}
          />
        </label>
        <button id="open-it" className="go" disabled={!path.trim()} onClick={() => open(path)}>
          Open
        </button>
        {(refused || problem) && <p className="problem">{refused || problem}</p>}
        {recent.length > 0 && (
          <>
            <h3>Open lately</h3>
            <ul id="recent">
              {recent.map((project) => (
                <li key={project.file}>
                  <a title="Open it" onClick={() => open(project.file)}>
                    <strong>{project.title}</strong>
                    <span className="soft small"> {project.file}</span>
                  </a>
                  <button
                    className="take"
                    title="Take it off this list. The project is not touched."
                    aria-label={`Forget ${project.title}`}
                    onClick={() => forget(project.file)}
                  >
                    ×
                  </button>
                </li>
              ))}
            </ul>
          </>
        )}
      </section>
      <NewProject onOpened={onOpened} />
    </main>
  );
}
