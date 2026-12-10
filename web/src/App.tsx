// Gulliver Bench's page (DESIGN.md §8): the bar, the library on the left, and beside it either the
// project's first page or one schema or model as a picture, with the properties of what is selected
// on the right. It draws what the bench gives it and holds no rules: which views there are, what
// each can be set to, what a thing's properties and links are, are all answers to commands.

import { useCallback, useEffect, useRef, useState } from "react";
import {
  call,
  chooseProject,
  inWindow,
  type Catalogue,
  type Changed,
  type Contents,
  type Library as Listed,
  type Look,
  type Offers,
  type ProjectSummary,
  type Shown,
  type Stamp,
  type ThingDetails,
  type Topics,
  type TopicSummary,
  type Variants as Listing,
  type VariantSummary,
} from "./bench";
import { Canvas } from "./Canvas";
import { Changes } from "./Changes";
import type { Change } from "./Edit";
import { Guide } from "./Guide";
import { Library } from "./Library";
import { Properties } from "./Properties";
import { Toolbar } from "./Toolbar";
import { Variants } from "./Variants";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

function Open({ problem, onOpened }: { problem: string; onOpened: () => void }) {
  return (
    <main id="open">
      <h1>Gulliver Bench</h1>
      <p>
        Open a project to begin. A project is a folder with a project file, <code>bench.yaml</code>,
        in it.
      </p>
      {inWindow() ? (
        <button
          className="go"
          onClick={async () => {
            if (await chooseProject()) onOpened();
          }}
        >
          Open a project…
        </button>
      ) : (
        <p className="soft">
          Start the bench on a project: <code>gulliver-bench serve path/to/bench.yaml</code>
        </p>
      )}
      {problem && <p className="problem">{problem}</p>}
    </main>
  );
}

function First({
  project,
  library,
  topics,
  onTopic,
}: {
  project: ProjectSummary;
  library: Listed | null;
  topics: TopicSummary[];
  onTopic: (name: string) => void;
}) {
  const count = (kind: string) => library?.ids.filter((id) => id.kind === kind).length ?? 0;
  return (
    <main id="first">
      <h1>{project.title}</h1>
      {project.about ? (
        <p className="about">{project.about}</p>
      ) : (
        <p className="soft">
          Nothing says what this project is about yet. Add <code>about:</code> to its{" "}
          <code>bench.yaml</code> and it is shown here.
        </p>
      )}
      {library && (
        <p>
          It holds <strong>{plural(count("schema"), "schema")}</strong>,{" "}
          <strong>{plural(count("model"), "model")}</strong> and{" "}
          {plural(library.tests.length, "test file")}. Choose one on the left to look at it.
        </p>
      )}
      <div className="columns">
        <section>
          <h2>Where things are</h2>
          <p className="soft small">{project.directory}</p>
          <table>
            <tbody>
              {project.places.map((place) => (
                <tr key={place.path} className={place.there ? "" : "absent"}>
                  <th>
                    <code>{place.path}</code>
                  </th>
                  <td>{place.holds}</td>
                  <td className="soft">{place.there ? "" : "not there yet"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
        <section>
          <h2>How to</h2>
          <ul className="topics">
            {topics.map((t) => (
              <li key={t.name}>
                <a onClick={() => onTopic(t.name)}>{t.title}</a>
                <br />
                <span className="soft">{t.about}</span>
              </li>
            ))}
          </ul>
        </section>
      </div>
    </main>
  );
}

export function App() {
  const [project, setProject] = useState<ProjectSummary | null>(null);
  const [problem, setProblem] = useState("");
  const [started, setStarted] = useState(false);
  const [library, setLibrary] = useState<Listed | null>(null);
  const [contents, setContents] = useState<Record<string, Contents | string>>({});
  const [catalogues, setCatalogues] = useState<Record<string, Catalogue>>({});
  const [look, setLook] = useState<Look | null>(null);
  // What is drawn, and what was asked to get it: so the canvas knows a different picture, which it
  // fits to the pane, from the same one drawn again because a file changed, which it leaves where
  // the person put it.
  const [drawn, setDrawn] = useState<{
    of: string;
    shown: Shown | null;
    problem: string;
  } | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [selected, setSelected] = useState<{ thing: ThingDetails | null; problem: string }>({
    thing: null,
    problem: "",
  });
  const [topics, setTopics] = useState<TopicSummary[]>([]);
  const [guide, setGuide] = useState<{ topic: string | null } | null>(null);
  const [turn, setTurn] = useState(0);
  // What is on screen: common, or a variant. Every reading command is asked for it.
  const [variant, setVariant] = useState("common");
  const [variants, setVariants] = useState<VariantSummary[]>([]);
  const [edit, setEdit] = useState(false);
  const [offers, setOffers] = useState<Offers | null>(null);
  const [listing, setListing] = useState(false);
  // What the last change did, or why it was not made.
  const [made, setMade] = useState<{ changed: Changed | null; problem: string } | null>(null);
  const stamp = useRef<unknown>(null);

  // Everything the page shows, asked for again: at the start, and whenever the library's files have
  // changed.
  const read = useCallback(async () => {
    try {
      setProject(await call<ProjectSummary>("project"));
      setProblem("");
    } catch (e) {
      setProject(null);
      setProblem(String(e) === "no project is open" ? "" : String(e));
      setStarted(true);
      return;
    }
    setStarted(true);
    setTurn((now) => now + 1);
    call<Topics>("guide").then(
      (g) => setTopics(g.topics),
      () => {},
    );
    try {
      call<Listing>("variants").then(
        (v) => setVariants(v.variants),
        () => {},
      );
      const listed = await call<Listed>("library", { variant });
      setLibrary(listed);
      for (const id of listed.ids)
        call<Contents>("contents", { target: id.target, variant }).then(
          (c) => setContents((now) => ({ ...now, [id.target]: c })),
          (e) => setContents((now) => ({ ...now, [id.target]: String(e) })),
        );
    } catch (e) {
      setProblem(String(e));
    }
  }, [variant]);

  useEffect(() => {
    read();
  }, [read]);
  useEffect(() => {
    if (!project) return;
    stamp.current = null;
    const tick = setInterval(async () => {
      try {
        const now = (await call<Stamp>("stamp", { variant })).stamp;
        if (stamp.current !== null && stamp.current !== now) read();
        stamp.current = now;
      } catch (e) {
        setProblem(String(e));
      }
    }, 3000);
    return () => clearInterval(tick);
  }, [project?.directory, variant, read]);

  // Opening a target: the bench says which views there are of it, and the first is where it starts.
  // What is selected changes with the target, never before it: a thing is asked about only in the
  // target it is in.
  const open = useCallback(
    async (target: string, select: string | null = null) => {
      try {
        const catalogue = catalogues[target] ?? (await call<Catalogue>("views", { target }));
        setCatalogues((now) => ({ ...now, [target]: catalogue }));
        setLook((now) =>
          now?.target === target
            ? now
            : { target, view: catalogue.views[0].name, set: {}, focus: null, shut: [] },
        );
        setChosen(select);
      } catch (e) {
        setProblem(String(e));
      }
    },
    [catalogues],
  );

  // The picture: asked for whenever what is looked at changes, or the library's files have. Only
  // what the person has set is sent; the bench knows where each view starts.
  const view = look && catalogues[look.target]?.views.find((v) => v.name === look.view);
  const asked = look ? JSON.stringify(look) : "";
  useEffect(() => {
    if (!look) {
      setDrawn(null);
      return;
    }
    let stale = false;
    const takes = {
      target: look.target,
      variant,
      view: look.view,
      ...look.set,
      ...(view?.focus && look.focus ? { focus: look.focus } : {}),
      ...(look.shut.length ? { shut: look.shut } : {}),
    };
    call<Shown>("view", takes).then(
      (shown) => {
        if (!stale) setDrawn({ of: asked, shown, problem: "" });
      },
      (e) => {
        if (!stale) setDrawn({ of: asked, shown: null, problem: String(e) });
      },
    );
    return () => {
      stale = true;
    };
  }, [asked, turn, variant]);

  // What is selected: the bench says what it is.
  useEffect(() => {
    if (!look || !chosen) {
      setSelected({ thing: null, problem: "" });
      return;
    }
    let stale = false;
    call<ThingDetails>("thing", { target: look.target, variant, id: chosen }).then(
      (thing) => {
        if (!stale) setSelected({ thing, problem: "" });
      },
      (e) => {
        if (!stale) setSelected({ thing: null, problem: String(e) });
      },
    );
    return () => {
      stale = true;
    };
  }, [look?.target, chosen, turn, variant]);

  // With Edit on, the bench says what can be added and what the selected thing may be given.
  useEffect(() => {
    setOffers(null);
    if (!edit || !look) return;
    let stale = false;
    const takes = { target: look.target, variant, ...(chosen ? { id: chosen } : {}) };
    call<Offers>("offers", takes).then(
      (offered) => {
        if (!stale) setOffers(offered);
      },
      () => {},
    );
    return () => {
      stale = true;
    };
  }, [edit, look?.target, chosen, turn, variant]);

  // One change. The bench says which variant it went into: a change made looking at common goes
  // into the person's draft, and the page moves there.
  const change = async (asked: Change) => {
    if (!look) return;
    try {
      const takes = { target: look.target, variant, change: asked };
      const changed = await call<Changed>("change", takes);
      setMade({ changed, problem: "" });
      if (asked.do === "remove-element") setChosen(null);
      if (changed.variant === variant) read();
      else setVariant(changed.variant);
    } catch (e) {
      setMade({ changed: null, problem: String(e) });
    }
  };
  const newVariant = async (name: string, about: string) => {
    try {
      const made = await call<VariantSummary>("new-variant", { name, about });
      setVariant(made.name);
      return null;
    } catch (e) {
      return String(e);
    }
  };

  const closeGuide = useCallback(() => setGuide(null), []);
  if (!started) return null;
  if (!project) return <Open problem={problem} onOpened={read} />;
  const home = () => {
    setLook(null);
    setChosen(null);
  };
  const toggle = (id: string) =>
    look &&
    setLook({
      ...look,
      shut: look.shut.includes(id) ? look.shut.filter((shut) => shut !== id) : [...look.shut, id],
    });
  const around = () =>
    look &&
    selected.thing &&
    setLook({ ...look, view: selected.thing.around, set: {}, shut: [], focus: selected.thing.id });
  // A view that starts from one thing starts from what is selected, when nothing was said.
  const looked = (next: Look) => setLook(next.focus || !chosen ? next : { ...next, focus: chosen });
  const listed = look && contents[look.target];
  const from =
    look?.focus && listed && typeof listed === "object"
      ? (listed.packages.flatMap((p) => p.things).find((t) => t.id === look.focus)?.name ??
        look.focus)
      : null;
  return (
    <>
      <header id="bar">
        <a id="project" title="This project's first page" onClick={home}>
          {project.title}
        </a>
        <Variants
          variants={variants}
          variant={variant}
          onVariant={(name) => {
            setMade(null);
            setVariant(name);
          }}
          onNew={newVariant}
        />
        <label id="edit" title="Make changes. They go into a variant; common is not touched.">
          <input type="checkbox" checked={edit} onChange={(e) => setEdit(e.target.checked)} /> Edit
        </label>
        <button
          id="list-changes"
          title="This variant's changes, and what the check says of them"
          disabled={variant === "common"}
          onClick={() => setListing(true)}
        >
          Changes
        </button>
        <span className="who">
          <span
            id="person"
            title="Who you are here: your changes will be kept in a folder under this name."
          >
            {project.person}
          </span>
          {inWindow() && (
            <button
              title="Open another project"
              onClick={async () => {
                if (await chooseProject()) {
                  home();
                  setVariant("common");
                  setMade(null);
                  setContents({});
                  setCatalogues({});
                  setLibrary(null);
                  read();
                }
              }}
            >
              Open…
            </button>
          )}
          <button
            className="help"
            title="How to: the guide"
            aria-label="The guide"
            onClick={() => setGuide({ topic: null })}
          >
            ?
          </button>
        </span>
      </header>
      <Library
        library={library}
        contents={contents}
        shown={look?.target ?? null}
        chosen={chosen}
        onShow={(target) => open(target)}
        onChoose={open}
      />
      {problem && (
        <p id="trouble" className="problem">
          {problem}
        </p>
      )}
      {made && (
        <div id="made" className={made.problem || made.changed?.broke.length ? "problem" : ""}>
          <button className="close" title="Close" aria-label="Close" onClick={() => setMade(null)}>
            ×
          </button>
          {made.problem}
          {made.changed && (
            <>
              Changed: {made.changed.what}.
              {made.changed.moved && (
                <>
                  {" "}
                  It went into your variant <strong>{made.changed.variant}</strong>, which is now on
                  screen. Common is as it was.
                </>
              )}
              {made.changed.broke.map((failure, i) => (
                <div key={i}>
                  The check now says: <strong>{failure.target}</strong> {failure.message}
                </div>
              ))}
            </>
          )}
        </div>
      )}
      {look && catalogues[look.target] ? (
        <main id="look">
          <Toolbar
            catalogue={catalogues[look.target]}
            look={look}
            picture={drawn?.shown?.kind === "picture" ? drawn.shown : null}
            from={from}
            onLook={looked}
            onAdd={edit ? () => setChosen(null) : null}
            onGuide={(topic) => setGuide({ topic })}
          />
          <Canvas
            shown={drawn?.shown ?? null}
            problem={drawn?.problem ?? ""}
            waiting={!drawn || drawn.of !== asked}
            chosen={chosen}
            fresh={drawn?.of ?? ""}
            onChoose={setChosen}
            onToggle={toggle}
          />
          <Properties
            selected={selected.thing}
            problem={selected.problem}
            kind={listed && typeof listed === "object" ? listed.kind : null}
            things={
              listed && typeof listed === "object" ? listed.packages.flatMap((p) => p.things) : []
            }
            offers={edit ? offers : null}
            onChange={change}
            onChoose={setChosen}
            onOpen={open}
            onAround={around}
            onClose={() => setChosen(null)}
            onGuide={(topic) => setGuide({ topic })}
          />
        </main>
      ) : (
        <First
          project={project}
          library={library}
          topics={topics}
          onTopic={(topic) => setGuide({ topic })}
        />
      )}
      {listing && (
        <Changes
          variant={variant}
          turn={turn}
          onUndone={read}
          onGuide={(topic) => setGuide({ topic })}
          onClose={() => setListing(false)}
        />
      )}
      {guide && (
        <Guide topic={guide.topic} onTopic={(topic) => setGuide({ topic })} onClose={closeGuide} />
      )}
    </>
  );
}
