// Gulliver Bench's page (DESIGN.md §8): the bar, the library on the left, and beside it either the project's first
// page or one schema or model laid out by package. It draws what the bench gives it and holds no rules.

import { useCallback, useEffect, useRef, useState } from "react";
import { call, chooseProject, inWindow, type Contents, type Library as Listed, type Project, type Topic } from "./bench";
import { Guide } from "./Guide";
import { Library } from "./Library";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

function Open({ problem, onOpened }: { problem: string; onOpened: () => void }) {
  return <main id="open">
    <h1>Gulliver Bench</h1>
    <p>Open a project to begin. A project is a folder with a project file, <code>bench.yaml</code>, in it.</p>
    {inWindow() ? <button className="go" onClick={async () => { if (await chooseProject()) onOpened(); }}>Open a project…</button>
      : <p className="soft">Start the bench on a project: <code>gulliver-bench serve path/to/bench.yaml</code></p>}
    {problem && <p className="problem">{problem}</p>}
  </main>;
}

function First({ project, library, topics, onTopic }: { project: Project; library: Listed | null; topics: Topic[]; onTopic: (name: string) => void }) {
  const count = (kind: string) => library?.ids.filter(id => id.kind === kind).length ?? 0;
  return <main id="first">
    <h1>{project.title}</h1>
    {project.about ? <p className="about">{project.about}</p> : <p className="soft">Nothing says what this project is about yet. Add <code>about:</code> to its <code>bench.yaml</code> and it is shown here.</p>}
    {library && <p>It holds <strong>{plural(count("schema"), "schema")}</strong>, <strong>{plural(count("model"), "model")}</strong> and {plural(library.tests.length, "test file")}. Choose one on the left to see it by package.</p>}
    <div className="columns">
      <section>
        <h2>Where things are</h2>
        <p className="soft small">{project.directory}</p>
        <table><tbody>{project.places.map(place => <tr key={place.path} className={place.there ? "" : "absent"}>
          <th><code>{place.path}</code></th><td>{place.holds}</td><td className="soft">{place.there ? "" : "not there yet"}</td>
        </tr>)}</tbody></table>
      </section>
      <section>
        <h2>How to</h2>
        <ul className="topics">{topics.map(t => <li key={t.name}><a onClick={() => onTopic(t.name)}>{t.title}</a><br /><span className="soft">{t.about}</span></li>)}</ul>
      </section>
    </div>
  </main>;
}

function ByPackage({ contents }: { contents: Contents | string | undefined }) {
  if (typeof contents === "string") return <main id="contents"><p className="problem">{contents}</p></main>;
  if (!contents) return <main id="contents"><p className="soft">Reading…</p></main>;
  const model = contents.kind === "model";
  return <main id="contents">
    <h1>{contents.id}</h1>
    <p className="soft">A {contents.kind}: {plural(contents.count, model ? "thing" : "class", model ? "things" : "classes")} in {plural(contents.packages.length, "package")}.</p>
    {contents.packages.map(p => <section key={p.name}>
      <h2 className={p.unpackaged ? "soft" : ""}>{p.name} <span className="soft small">{p.things.length}</span></h2>
      <table><tbody>{p.things.map(t => <tr key={t.id}><th>{t.name}</th>{model && <td>{t.class}</td>}<td className="soft"><code>{t.short}</code></td></tr>)}</tbody></table>
    </section>)}
  </main>;
}

export function App() {
  const [project, setProject] = useState<Project | null>(null);
  const [problem, setProblem] = useState("");
  const [started, setStarted] = useState(false);
  const [library, setLibrary] = useState<Listed | null>(null);
  const [contents, setContents] = useState<Record<string, Contents | string>>({});
  const [shown, setShown] = useState<string | null>(null);
  const [topics, setTopics] = useState<Topic[]>([]);
  const [guide, setGuide] = useState<{ topic: string | null } | null>(null);
  const stamp = useRef<unknown>(null);

  // Everything the page shows, asked for again: at the start, and whenever the library's files have changed.
  const read = useCallback(async () => {
    try {
      setProject(await call<Project>("project"));
      setProblem("");
    } catch (e) {
      setProject(null); setProblem(String(e) === "no project is open" ? "" : String(e)); setStarted(true);
      return;
    }
    setStarted(true);
    call<{ topics: Topic[] }>("guide").then(g => setTopics(g.topics), () => {});
    try {
      const listed = await call<Listed>("library");
      setLibrary(listed);
      for (const id of listed.ids) call<Contents>("contents", { target: id.target }).then(c => setContents(now => ({ ...now, [id.target]: c })), e => setContents(now => ({ ...now, [id.target]: String(e) })));
    } catch (e) { setProblem(String(e)); }
  }, []);

  useEffect(() => { read(); }, [read]);
  useEffect(() => {
    if (!project) return;
    const tick = setInterval(async () => {
      try {
        const now = (await call<{ stamp: unknown }>("stamp")).stamp;
        if (stamp.current !== null && stamp.current !== now) read();
        stamp.current = now;
      } catch (e) { setProblem(String(e)); }
    }, 3000);
    return () => clearInterval(tick);
  }, [project?.directory, read]);

  const closeGuide = useCallback(() => setGuide(null), []);
  if (!started) return null;
  if (!project) return <Open problem={problem} onOpened={read} />;
  return <>
    <header id="bar">
      <a id="project" title="This project's first page" onClick={() => setShown(null)}>{project.title}</a>
      <span className="chip" title="What everyone on the project works from. The bench never edits it; changes are made in variants, which come at a later step.">{project.variant}</span>
      <span className="who">
        <span id="person" title="Who you are here: your changes will be kept in a folder under this name.">{project.person}</span>
        {inWindow() && <button title="Open another project" onClick={async () => { if (await chooseProject()) { setShown(null); setContents({}); setLibrary(null); read(); } }}>Open…</button>}
        <button className="help" title="How to: the guide" aria-label="The guide" onClick={() => setGuide({ topic: null })}>?</button>
      </span>
    </header>
    <Library library={library} contents={contents} shown={shown} onShow={setShown} />
    {problem && <p id="trouble" className="problem">{problem}</p>}
    {shown ? <ByPackage contents={contents[shown]} /> : <First project={project} library={library} topics={topics} onTopic={topic => setGuide({ topic })} />}
    {guide && <Guide topic={guide.topic} onTopic={topic => setGuide({ topic })} onClose={closeGuide} />}
  </>;
}
