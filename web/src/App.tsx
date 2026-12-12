// Gulliver Bench's page (DESIGN.md §8): the bar, the library on the left, and beside it either the
// project's first page or one schema or model as a picture, with the properties of what is selected
// on the right. It draws what the bench gives it and holds no rules: which views there are, what
// each can be set to, what a thing's properties and links are, are all answers to commands.

import { useCallback, useEffect, useRef, useState } from "react";
import {
  call,
  callInParts,
  Refusal,
  type Catalogue,
  type Changed,
  type Contents,
  type Library as Listed,
  type Look,
  type Begun,
  type Offers,
  type Part,
  type ProjectSummary,
  type Shown,
  type Stamp,
  type Texts,
  type TextSummary,
  type ThingDetails,
  type Topics,
  type TopicSummary,
  type Variants as Listing,
  type VariantSummary,
} from "./bench";
import { Canvas } from "./Canvas";
import { Changes } from "./Changes";
import { Compare } from "./Compare";
import { Document } from "./Document";
import type { Change } from "./Edit";
import { Guide } from "./Guide";
import { Find } from "./Find";
import { Library, type Folds } from "./Library";
import { Properties } from "./Properties";
import { Said } from "./Said";
import { noteRecent, useRemembered } from "./remembered";
import { Start } from "./Start";
import { Toolbar } from "./Toolbar";
import { Variants } from "./Variants";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

// The edge between two panes: dragging it makes one wider and the other narrower.
function Splitter({ id, onDrag }: { id: string; onDrag: (by: number) => void }) {
  const held = useRef(false);
  return (
    <div
      id={id}
      className="splitter"
      role="separator"
      aria-orientation="vertical"
      title="Drag to make this pane wider or narrower"
      onPointerDown={(e) => {
        held.current = true;
        // The pointer is kept, so the drag goes on when it leaves this thin edge.
        e.currentTarget.setPointerCapture?.(e.pointerId);
      }}
      onPointerMove={(e) => held.current && onDrag(e.movementX)}
      onPointerUp={() => (held.current = false)}
      onPointerCancel={() => (held.current = false)}
    />
  );
}

// Somewhere a person has been: a schema or model, and what was selected in it.
interface Place {
  target: string | null;
  chosen: string | null;
}
const same = (a: Place, b: Place) => a.target === b.target && a.chosen === b.chosen;

// What the page last did for the person, said in a line at the foot of the window: a change and
// what the check says of it, something larger that was done, or why a change was not made.
type Notice =
  | { kind: "changed"; changed: Changed }
  | { kind: "done"; says: string }
  | { kind: "refused"; why: string };
const within = (least: number, value: number, most: number) =>
  Math.min(most, Math.max(least, value));

// The line at the foot of the window that says what was last done.
function Noticed({
  notice,
  onGo,
  onClose,
}: {
  notice: Notice;
  onGo: (target: string, id: string) => void;
  onClose: () => void;
}) {
  const wrong =
    notice.kind === "refused" || (notice.kind === "changed" && notice.changed.broke.length > 0);
  return (
    <div id="made" className={wrong ? "problem" : ""}>
      <button className="close" title="Close" aria-label="Close" onClick={onClose}>
        ×
      </button>
      {notice.kind === "refused" && <Said text={notice.why} />}
      {notice.kind === "done" && notice.says}
      {notice.kind === "changed" && (
        <>
          Changed: <Said text={notice.changed.what} />.
          {notice.changed.moved && (
            <>
              {" "}
              It went into your variant <strong>{notice.changed.variant}</strong>, which is now on
              screen. Common is as it was.
            </>
          )}
          {notice.changed.broke.map((failure, i) => (
            <div key={i}>
              The check now says: <strong>{failure.target}</strong> <Said text={failure.message} />
              {failure.things.map((thing) => (
                <a
                  key={thing.id}
                  className="go-to"
                  title="Go to it"
                  onClick={() => onGo(failure.target, thing.id)}
                >
                  {thing.name} →
                </a>
              ))}
            </div>
          ))}
        </>
      )}
    </div>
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

function Workspace({ project, onStart }: { project: ProjectSummary; onStart: () => void }) {
  // What is kept of how this person left this project.
  const scope = `${project.file}|${project.person}`;
  const [problem, setProblem] = useState("");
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
  const [variant, setVariant] = useRemembered(scope, "variant", "common");
  const [variants, setVariants] = useState<VariantSummary[]>([]);
  const [edit, setEdit] = useState(false);
  const [offers, setOffers] = useState<Offers | null>(null);
  const [listing, setListing] = useState(false);
  // The version what is on screen is compared with, and whether the list of differences is up.
  const [against, setAgainst] = useState("");
  const [comparing, setComparing] = useState(false);
  const [notice, setNotice] = useState<Notice | null>(null);
  // The texts of the version on screen; the one that is open, by name; and the thing picked while
  // it is, which may be of any schema or model the text points at.
  const [texts, setTexts] = useState<TextSummary[]>([]);
  const [reading, setReading] = useState<string | null>(null);
  const [picked, setPicked] = useState<{ target: string; id: string } | null>(null);
  const stamp = useRef<unknown>(null);
  // Kept from one time to the next: what is folded in the library, how wide the panes are, the
  // view the person chose (the last, and the last of a schema and of a model), and what they were
  // looking at.
  const [folds, setFolds] = useRemembered<Folds>(scope, "folds", {});
  const [widths, setWidths] = useRemembered(scope, "widths", { library: 290, properties: 340 });
  const [liked, setLiked] = useRemembered(scope, "view", { last: "", schema: "", model: "" });
  const [last, setLast] = useRemembered<string | null>(scope, "target", null);
  const restored = useRef(false);
  // Where the person has been, and where among it they are now.
  const [trail, setTrail] = useState<{ places: Place[]; at: number }>({
    places: [{ target: null, chosen: null }],
    at: 0,
  });

  // Everything the page shows, asked for again: at the start, and whenever the library's files have
  // changed.
  const read = useCallback(async () => {
    setProblem("");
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
  }, [variant, read]);

  // Opening a target: the bench says which views there are of it. It starts in the view the person
  // chose last, where the target has that view and the view has what it needs; else in the view
  // they chose last for a target of its kind; else in the first. What is selected changes with the
  // target, never before it: a thing is asked about only in the target it is in.
  const open = useCallback(
    async (target: string, select: string | null = null) => {
      try {
        const catalogue = catalogues[target] ?? (await call<Catalogue>("views", { target }));
        setCatalogues((now) => ({ ...now, [target]: catalogue }));
        const fits = (name: string) =>
          catalogue.views.some((v) => v.name === name && (!v.focus || select));
        const view = [liked.last, liked[catalogue.kind]].find(fits) ?? catalogue.views[0].name;
        setLook((now) =>
          now?.target === target ? now : { target, view, set: {}, focus: select, shut: null },
        );
        setChosen(select);
        setReading(null);
      } catch (e) {
        setProblem(String(e));
      }
    },
    [catalogues, liked],
  );

  // What was on screen last time is opened again, once the library is known to still have it.
  useEffect(() => {
    if (!library || restored.current) return;
    restored.current = true;
    if (last && library.ids.some((id) => id.target === last)) open(last);
  }, [library]);
  useEffect(() => {
    if (restored.current) setLast(look?.target ?? null);
  }, [look?.target]);

  // The widths of the panes are the page's to set, and the style sheet's to use.
  useEffect(() => {
    const style = document.documentElement.style;
    style.setProperty("--library", `${widths.library}px`);
    style.setProperty("--properties", `${widths.properties}px`);
  }, [widths]);

  // Each new place is added to the trail after where the person now is; going back and forward
  // moves along it, and adds nothing.
  const here: Place = { target: look?.target ?? null, chosen };
  useEffect(() => {
    setTrail((now) =>
      same(now.places[now.at], here)
        ? now
        : { places: [...now.places.slice(0, now.at + 1), here], at: now.at + 1 },
    );
  }, [here.target, here.chosen]);
  const step = useCallback(
    (by: number) => {
      const to = trail.places[trail.at + by];
      if (!to) return;
      setTrail({ ...trail, at: trail.at + by });
      if (to.target) open(to.target, to.chosen);
      else {
        setLook(null);
        setChosen(null);
      }
    },
    [trail, open],
  );
  useEffect(() => {
    const keyed = (e: KeyboardEvent) => {
      const back = (e.metaKey && e.key === "[") || (e.altKey && e.key === "ArrowLeft");
      const forward = (e.metaKey && e.key === "]") || (e.altKey && e.key === "ArrowRight");
      if (!back && !forward) return;
      e.preventDefault();
      step(back ? -1 : 1);
    };
    window.addEventListener("keydown", keyed);
    return () => window.removeEventListener("keydown", keyed);
  }, [step]);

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
      ...(against ? { against } : {}),
      ...look.set,
      ...(view?.focus && look.focus ? { focus: look.focus } : {}),
      ...(look.shut ? { shut: look.shut } : {}),
    };
    // A text arrives in reading order, section by section, and is drawn as it does. Anything
    // else arrives whole.
    let shown: Shown | null = null;
    const arrived = (part: Part) => {
      if (stale) return;
      if (part.part === "whole") shown = part.answer as Shown;
      if (part.part === "begin") shown = part.answer;
      if (part.part === "section" && shown?.kind === "words")
        shown = { ...shown, sections: [...shown.sections, part.section] };
      if (part.part !== "end") setDrawn({ of: asked, shown, problem: "" });
    };
    callInParts("view", takes, arrived).catch((e) => {
      if (!stale) setDrawn({ of: asked, shown: null, problem: String(e) });
    });
    return () => {
      stale = true;
    };
  }, [asked, turn, variant, against]);

  // What is selected: the bench says what it is.
  // While a text is open it is the thing picked there; otherwise the one chosen in what is looked at.
  const about = reading ? picked : look && chosen ? { target: look.target, id: chosen } : null;
  const aboutKey = about ? `${about.target} ${about.id}` : "";
  useEffect(() => {
    if (!about) {
      setSelected({ thing: null, problem: "" });
      return;
    }
    let stale = false;
    const beside = against ? { against } : {};
    call<ThingDetails>("thing", { ...about, variant, ...beside }).then(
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
  }, [aboutKey, turn, variant, against]);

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
      setNotice({ kind: "changed", changed });
      // What was added is selected, to go on with; what was removed is no longer there to be.
      if (changed.added) setChosen(changed.added);
      if (changed.removed) setChosen(null);
      if (changed.variant === variant) read();
      else setVariant(changed.variant);
    } catch (e) {
      setNotice({ kind: "refused", why: String(e) });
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

  // The version on screen, as the bench lists it: whether it has changes, and what it can be
  // compared with. A comparison with something it cannot be compared with is dropped.
  const current = variants.find((known) => known.name === variant);
  const comparable = current?.compare_with ?? [];
  useEffect(() => {
    if (against && current && !comparable.includes(against)) setAgainst("");
  }, [current, against]);

  const closeGuide = useCallback(() => setGuide(null), []);
  const home = () => {
    setLook(null);
    setChosen(null);
  };
  // What is shut starts from what the picture on screen says is: the view may have chosen it.
  const shutNow = drawn?.shown?.kind === "picture" ? drawn.shown.shut : [];
  const toggle = (id: string) =>
    look &&
    setLook({
      ...look,
      shut: shutNow.includes(id) ? shutNow.filter((shut) => shut !== id) : [...shutNow, id],
    });
  const openAll = () => look && setLook({ ...look, shut: [] });
  const around = () =>
    look &&
    selected.thing &&
    setLook({
      ...look,
      view: selected.thing.around,
      set: {},
      shut: null,
      focus: selected.thing.id,
    });
  // A view that starts from one thing starts from what is selected, when nothing was said. The
  // view a person chooses is kept, to be where the next schema or model opens.
  const looked = (next: Look) => {
    const kind = catalogues[next.target]?.kind;
    if (kind && next.view !== look?.view)
      setLiked({ ...liked, last: next.view, [kind]: next.view });
    setLook(next.focus || !chosen ? next : { ...next, focus: chosen });
  };
  const listed = look && contents[look.target];
  // Opens a text of the version on screen. Nothing is picked in it yet.
  const readText = (name: string) => {
    setPicked(null);
    setReading(name);
  };
  // Starts a text from what is on screen, and opens it in the variant it went into.
  const newText = async (title: string) => {
    if (!look) return;
    const from = { target: look.target, variant, view: look.view };
    const focus = view?.focus && look.focus ? { focus: look.focus } : {};
    try {
      const made = await call<Begun>("new-text", {
        ...from,
        ...focus,
        ...(title ? { title } : {}),
      });
      if (made.variant === variant) read();
      else setVariant(made.variant);
      readText(made.name);
    } catch (e) {
      setProblem(String(e));
    }
  };
  const go = (target: string, id: string) => {
    setListing(false);
    setComparing(false);
    open(target, id);
  };
  const widen = (pane: "library" | "properties", by: number) =>
    setWidths((now) => ({
      ...now,
      [pane]:
        pane === "library"
          ? within(180, now.library + by, 640)
          : within(240, now.properties + by, 760),
    }));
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
        <span id="trail">
          <button
            title="Back to what you were looking at (⌘[)"
            aria-label="Back"
            disabled={trail.at === 0}
            onClick={() => step(-1)}
          >
            ◀
          </button>
          <button
            title="Forward again (⌘])"
            aria-label="Forward"
            disabled={trail.at >= trail.places.length - 1}
            onClick={() => step(1)}
          >
            ▶
          </button>
        </span>
        <Variants
          variants={variants}
          variant={variant}
          onVariant={(name) => {
            setNotice(null);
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
          disabled={!current?.lists_changes}
          onClick={() => setListing(true)}
        >
          Changes
        </button>
        <span id="compare">
          <select
            id="against"
            aria-label="Compare with"
            title="Mark on the picture what this version added, changed and removed, compared with another"
            value={against}
            onChange={(e) => setAgainst(e.target.value)}
          >
            <option value="">Compare with…</option>
            {comparable.map((name) => (
              <option key={name} value={name}>
                {name}
              </option>
            ))}
          </select>
          <button
            id="list-differences"
            title="Everything that differs, and what the check says of each"
            disabled={!against}
            onClick={() => setComparing(true)}
          >
            Differences
          </button>
        </span>
        <Find variant={variant} onGo={go} />
        <span className="who">
          <span
            id="person"
            title="Who you are here: your changes will be kept in a folder under this name."
          >
            {project.person}
          </span>
          <button id="start" title="Open another project, or make a new one" onClick={onStart}>
            Open…
          </button>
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
        folds={folds}
        onFold={(key, open) => setFolds((now) => ({ ...now, [key]: open }))}
        onShow={(target) => open(target)}
        onChoose={reading ? (target, id) => setPicked({ target, id }) : open}
        texts={texts}
        reading={reading}
        onRead={readText}
        onNewText={look ? newText : null}
      />
      <Splitter id="split-library" onDrag={(by) => widen("library", by)} />
      {problem && (
        <p id="trouble" className="problem">
          <Said text={problem} />
        </p>
      )}
      {notice && <Noticed notice={notice} onGo={go} onClose={() => setNotice(null)} />}
      {reading ? (
        <main id="look" className="reading">
          <Document
            variant={variant}
            name={reading}
            turn={turn}
            link={selected.thing?.link ?? null}
            onPick={(target, id) => setPicked({ target, id })}
            onWritten={(into) => (into === variant ? read() : setVariant(into))}
            onClose={() => setReading(null)}
            onGuide={(topic) => setGuide({ topic })}
          />
          <Properties
            selected={selected.thing}
            problem={selected.problem}
            kind={null}
            things={[]}
            offers={null}
            onChange={change}
            onChoose={(id) => picked && setPicked({ target: picked.target, id })}
            onOpen={open}
            onAround={() => picked && open(picked.target, picked.id)}
            onClose={() => setPicked(null)}
            onGuide={(topic) => setGuide({ topic })}
            onRead={readText}
          />
          <Splitter id="split-properties" onDrag={(by) => widen("properties", -by)} />
        </main>
      ) : look && catalogues[look.target] ? (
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
            onAll={openAll}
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
            onRead={readText}
          />
          <Splitter id="split-properties" onDrag={(by) => widen("properties", -by)} />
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
          summary={current}
          turn={turn}
          onUndone={read}
          onCompacted={read}
          onAdopted={() => {
            setListing(false);
            setNotice({ kind: "done", says: `Adopted: common now says what ${variant} said.` });
            setVariant("common");
          }}
          onShared={(name) => {
            setListing(false);
            const says = `Shared: your changes are in ${name}, where everyone on the project reads them.`;
            setNotice({ kind: "done", says });
            if (name === variant) read();
            else setVariant(name);
          }}
          onGo={go}
          onGuide={(topic) => setGuide({ topic })}
          onClose={() => setListing(false)}
        />
      )}
      {comparing && against && (
        <Compare
          from={against}
          to={variant}
          turn={turn}
          onGo={(target, id, removed) => {
            // What was removed is only in the version compared from: go there to see it.
            if (removed) {
              setAgainst("");
              setVariant(against);
            }
            go(target, id);
          }}
          onGuide={(topic) => setGuide({ topic })}
          onClose={() => setComparing(false)}
        />
      )}
      {guide && (
        <Guide topic={guide.topic} onTopic={(topic) => setGuide({ topic })} onClose={closeGuide} />
      )}
    </>
  );
}
