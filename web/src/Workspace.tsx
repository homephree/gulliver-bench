// One open project (DESIGN.md §8): the bar, the library on the left, and beside it either the
// project's first page, a text, or one schema or model in a view, with the properties of what is
// selected on the right. It draws what the bench gives it and holds no rules: which views there
// are, what each can be set to, what a thing's properties and links are, are all answers to
// commands. What it keeps is what the person is looking at; reading.ts, picture.ts, selection.ts
// and trail.ts ask the bench for what that shows.

import { useCallback, useEffect, useRef, useState } from "react";
import { Bar } from "./Bar";
import {
  call,
  type Asked,
  type Begun,
  type Catalogue,
  type Changed,
  type Filter,
  type KeptView,
  type Look,
  type ProjectSummary,
  type Removed,
  type SavedView,
  type VariantSummary,
} from "./bench";
import { Canvas } from "./Canvas";
import { Changes } from "./Changes";
import { Compare } from "./Compare";
import { Document } from "./Document";
import type { Change } from "./Edit";
import { First } from "./First";
import { Guide } from "./Guide";
import { Library, type Folds } from "./Library";
import { Noticed, type Notice } from "./Notice";
import { Splitter, usePanes } from "./panes";
import { asking, lookOf, usePicture } from "./picture";
import { Properties } from "./Properties";
import { useReading } from "./reading";
import { useRemembered } from "./remembered";
import { Said } from "./Said";
import { proposing, useOffers, useSelected, type About } from "./selection";
import { Toolbar } from "./Toolbar";
import { useTrail, type Place } from "./trail";

/// The saved view that what is on screen came from: its name and title, what it is for, the words
/// it was made from when it was made by asking, and what it is a view of.
interface Kept {
  name: string;
  title: string;
  about: string | null;
  prompt: string | null;
  target: string;
}

export function Workspace({ project, onStart }: { project: ProjectSummary; onStart: () => void }) {
  // What is kept of how this person left this project.
  const scope = `${project.file}|${project.person}`;
  const [problem, setProblem] = useState("");
  // What is on screen: common, or a variant. Every reading command is asked for it.
  const [variant, setVariant] = useRemembered(scope, "variant", "common");
  const { library, contents, variants, texts, views, topics, turn, read } = useReading(
    variant,
    setVariant,
    setProblem,
  );
  // What is looked at, and how: a schema or model, in a view. And what is selected in it.
  const [catalogues, setCatalogues] = useState<Record<string, Catalogue>>({});
  const [look, setLook] = useState<Look | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [edit, setEdit] = useState(false);
  // The version what is on screen is compared with.
  const [against, setAgainst] = useState("");
  // What is open over the page: the guide, the variant's changes, the list of differences.
  const [guide, setGuide] = useState<{ topic: string | null } | null>(null);
  const [listing, setListing] = useState(false);
  const [comparing, setComparing] = useState(false);
  const [notice, setNotice] = useState<Notice | null>(null);
  // The text that is open, by name, and the thing picked while it is, which may be of any schema
  // or model the text points at.
  const [reading, setReading] = useState<string | null>(null);
  const [picked, setPicked] = useState<About | null>(null);
  // The saved view that what is on screen came from, and how many have been shown: a view shown
  // fills the toolbar in afresh.
  const [kept, setKept] = useState<Kept | null>(null);
  // What was last asked for in words, and how far the agent has got with it.
  const [request, setRequest] = useState<Asked | null>(null);
  const [shown, setShown] = useState(0);
  // Kept from one time to the next: what is folded in the library, the view the person chose (the
  // last, and the last of a schema and of a model), and what they were looking at.
  const [folds, setFolds] = useRemembered<Folds>(scope, "folds", {});
  const [liked, setLiked] = useRemembered(scope, "view", { last: "", schema: "", model: "" });
  const [last, setLast] = useRemembered<string | null>(scope, "target", null);
  const restored = useRef(false);
  const widen = usePanes(scope);

  // Selecting a thing. A view that starts from one thing starts again from what is selected, so a
  // person walks from thing to thing by clicking.
  const choose = useCallback(
    (id: string | null) => {
      setChosen(id);
      if (!id) return;
      setLook((now) => {
        const startsFromOne =
          now && catalogues[now.target]?.views.find((v) => v.name === now.view)?.focus;
        return now && startsFromOne && now.focus !== id ? { ...now, focus: id, shut: null } : now;
      });
    },
    [catalogues],
  );

  // Opening a target: the bench says which views there are of it. It starts in the view the person
  // chose last, where the target has that view and the view has what it needs; else in the view
  // they chose last for a target of its kind; else in the first. What is selected changes with the
  // target, never before it: a thing is asked about only in the target it is in.
  const open = useCallback(
    async (target: string, select: string | null = null) => {
      try {
        const catalogue = catalogues[target] ?? (await call<Catalogue>("views", { target }));
        setCatalogues((now) => ({ ...now, [target]: catalogue }));
        // A target opens with no filter, so not in the view that is only of a query.
        const fits = (name: string) =>
          catalogue.views.some((v) => v.name === name && (!v.focus || select) && !v.of_a_query);
        const view = [liked.last, liked[catalogue.kind]].find(fits) ?? catalogue.views[0].name;
        setLook((now) =>
          now?.target === target ? now : { target, view, set: {}, focus: select, shut: null },
        );
        choose(select);
        setReading(null);
      } catch (e) {
        setProblem(String(e));
      }
    },
    [catalogues, liked, choose],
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

  const goTo = useCallback(
    (place: Place) => {
      if (place.target) open(place.target, place.chosen);
      else {
        setLook(null);
        setChosen(null);
      }
    },
    [open],
  );
  const trail = useTrail({ target: look?.target ?? null, chosen }, goTo);

  const view = (look && catalogues[look.target]?.views.find((v) => v.name === look.view)) || null;
  const { drawn, asked } = usePicture(look, view, variant, against, turn);
  // What is selected: while a text is open it is the thing picked there; otherwise the one chosen
  // in what is looked at.
  const about = reading ? picked : look && chosen ? { target: look.target, id: chosen } : null;
  const selected = useSelected(about, variant, against, turn);
  const offers = useOffers(edit, look?.target ?? null, chosen, variant, turn);
  const propose = proposing(look?.target ?? null, variant);

  // One change. The bench says which variant it went into: a change made looking at common goes
  // into the person's draft, and the page moves there.
  const change = async (asked: Change) => {
    if (!look) return;
    try {
      const takes = { target: look.target, variant, change: asked };
      const changed = await call<Changed>("change", takes);
      setNotice({ kind: "changed", changed });
      // What was added is selected, to go on with; what was removed is no longer there to be. A
      // thing renamed is both, and stays selected under the id it now has.
      if (changed.added) setChosen(changed.added);
      else if (changed.removed) setChosen(null);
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
  // Sets the filter, changes it or takes it off. A view of what a query answers has nothing to
  // show once the filter is no query, so the target goes back to the view it opens in.
  const filtered = (filter: Filter | null) => {
    if (!look) return;
    const views = catalogues[look.target]?.views ?? [];
    const here = views.find((v) => v.name === look.view);
    const asked = !!filter && "query" in filter.select;
    const view = here?.of_a_query && !asked ? views[0].name : look.view;
    setLook({ ...look, filter, view, shut: null });
  };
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
  const keptHere = kept && look?.target === kept.target ? kept : null;
  // Shows a saved view: what it is of, in the view it was kept in, with its filter filled in.
  const showView = async (saved: SavedView) => {
    if (!saved.ask) {
      setProblem(saved.problems.join(" "));
      return;
    }
    try {
      const asked = lookOf(saved.ask as Record<string, unknown>);
      const catalogue =
        catalogues[asked.target] ?? (await call<Catalogue>("views", { target: asked.target }));
      setCatalogues((now) => ({ ...now, [asked.target]: catalogue }));
      setLook({ ...asked, view: asked.view || catalogue.views[0].name });
      setChosen(asked.focus);
      setReading(null);
      const { name, title, about, prompt } = saved;
      setKept({ name, title, about, prompt, target: asked.target });
      setShown((now) => now + 1);
    } catch (e) {
      setProblem(String(e));
    }
  };
  // Keeps what is on screen as a saved view. Kept under the title the view on screen has, it is
  // that view written again; under another, a new one.
  const keep = async (title: string) => {
    if (!look) return;
    // Kept again, a view still says what it is for and the words it was first made from.
    const about = keptHere?.about ? { about: keptHere.about } : {};
    const prompt = keptHere?.prompt ? { prompt: keptHere.prompt } : {};
    const name = keptHere?.title === title ? { name: keptHere.name } : {};
    try {
      const takes = { variant, title, ...name, ...about, ...prompt, view: asking(look, view) };
      const made = await call<KeptView>("save-view", takes);
      setKept({
        name: made.name,
        title,
        about: keptHere?.about ?? null,
        prompt: keptHere?.prompt ?? null,
        target: look.target,
      });
      setNotice({
        kind: "done",
        says: `Kept: the view ${title} is in your changes to ${made.variant}.`,
      });
      if (made.variant === variant) read();
      else setVariant(made.variant);
    } catch (e) {
      setNotice({ kind: "refused", why: String(e) });
    }
  };
  // Asks for a view in words: the bench starts an agent, and says at once that it has.
  const ask = async (words: string) => {
    if (!look) return;
    try {
      setRequest(await call<Asked>("ask", { prompt: words, variant, target: look.target }));
    } catch (e) {
      setNotice({ kind: "refused", why: String(e) });
    }
  };
  // What came of asking: the view the agent kept is shown, in the variant it was kept in.
  const answered = async (now: Asked) => {
    setRequest(now);
    if (now.stage === "failed") setNotice({ kind: "refused", why: now.said });
    const [made] = now.kept;
    if (!made) return;
    try {
      const listed = await call<{ views: SavedView[] }>("saved-views", { variant: made.variant });
      const saved = listed.views.find((view) => view.name === made.name);
      if (made.variant === variant) read();
      else setVariant(made.variant);
      if (saved) await showView(saved);
      setNotice({ kind: "done", says: now.said });
    } catch (e) {
      setProblem(String(e));
    }
  };
  // While an agent is at work, the bench is asked every two seconds how it is going.
  const waitingFor = request?.stage === "asking" ? request.id : null;
  const whenAnswered = useRef(answered);
  whenAnswered.current = answered;
  useEffect(() => {
    if (waitingFor === null) return;
    const every = window.setInterval(async () => {
      const now = await call<Asked>("asked", { id: waitingFor }).catch(() => null);
      if (now && now.stage !== "asking") whenAnswered.current(now);
    }, 2000);
    return () => window.clearInterval(every);
  }, [waitingFor]);
  const removeView = async (saved: SavedView) => {
    try {
      await call<Removed>("remove-view", { variant, name: saved.name });
      setNotice({ kind: "done", says: `Removed: your view ${saved.title}.` });
      read();
    } catch (e) {
      setNotice({ kind: "refused", why: String(e) });
    }
  };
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
  const from =
    look?.focus && listed && typeof listed === "object"
      ? (listed.packages.flatMap((p) => p.things).find((t) => t.id === look.focus)?.name ??
        look.focus)
      : null;
  return (
    <>
      <Bar
        project={project}
        trail={trail}
        variants={variants}
        variant={variant}
        edit={edit}
        against={against}
        onHome={home}
        onVariant={(name) => {
          setNotice(null);
          setVariant(name);
        }}
        onNewVariant={newVariant}
        onEdit={setEdit}
        onChanges={() => setListing(true)}
        onAgainst={setAgainst}
        onDifferences={() => setComparing(true)}
        onGo={go}
        onStart={onStart}
        onGuide={() => setGuide({ topic: null })}
      />
      <Library
        library={library}
        contents={contents}
        shown={look?.target ?? null}
        chosen={chosen}
        folds={folds}
        onFold={(key, open) => setFolds((now) => ({ ...now, [key]: open }))}
        onShow={(target) => open(target)}
        onChoose={reading ? (target, id) => setPicked({ target, id }) : open}
        views={views}
        kept={reading ? null : (keptHere?.name ?? null)}
        onView={showView}
        onRemoveView={removeView}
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
            propose={propose}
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
            key={shown}
            catalogue={catalogues[look.target]}
            look={look}
            picture={drawn?.shown?.kind === "picture" ? drawn.shown : null}
            selected={drawn?.shown?.selected ?? null}
            variant={variant}
            turn={turn}
            chosen={chosen}
            from={from}
            onLook={looked}
            onFilter={filtered}
            keptAs={keptHere?.title ?? ""}
            madeFrom={keptHere?.prompt ?? null}
            request={request}
            onAsk={ask}
            onKeep={keep}
            onAdd={edit ? () => setChosen(null) : null}
            onGuide={(topic) => setGuide({ topic })}
          />
          <Canvas
            shown={drawn?.shown ?? null}
            problem={drawn?.problem ?? ""}
            waiting={!drawn || drawn.of !== asked}
            chosen={chosen}
            fresh={drawn?.of ?? ""}
            onChoose={choose}
            onToggle={toggle}
            onAll={openAll}
            onFilter={look.filter ? null : () => filtered({ select: { form: {} }, around: false })}
          />
          <Properties
            selected={selected.thing}
            problem={selected.problem}
            kind={listed && typeof listed === "object" ? listed.kind : null}
            things={
              listed && typeof listed === "object" ? listed.packages.flatMap((p) => p.things) : []
            }
            offers={edit ? offers : null}
            propose={propose}
            onChange={change}
            onChoose={choose}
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
