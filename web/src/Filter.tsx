// The filter (docs/QUERY-VIEWS.md §7): which things the view on screen keeps. A person says it by
// choosing in boxes, by writing a query, or by picking one of Gulliver's viewpoints. What the
// boxes offer is what the bench says can be selected (`selectable`), and how much was kept is what
// the view answered: the page works neither out.

import { useEffect, useState } from "react";
import {
  call,
  type Asked,
  type End,
  type Filter as Filtering,
  type Form,
  type LinkAsked,
  type Select,
  type Selectable,
  type Selected,
} from "./bench";

/// The ways of saying a selection, in the order they are offered. The last is in words: the
/// bench has an agent find the filter that says them, and keep it as a saved view.
const WAYS = [
  { way: "form", title: "Boxes" },
  { way: "query", title: "SPARQL" },
  { way: "viewpoint", title: "Viewpoint" },
  { way: "words", title: "Ask" },
] as const;
type Way = (typeof WAYS)[number]["way"];

/// The ends of a link a thing can be asked to be at.
const ENDS: { end: End; title: string }[] = [
  { end: "either", title: "at either end" },
  { end: "leaves", title: "leaving it" },
  { end: "arrives", title: "arriving at it" },
];

const wayOf = (select: Select): Way =>
  "query" in select ? "query" : "viewpoint" in select ? "viewpoint" : "form";

export function Filter({
  target,
  variant,
  turn,
  filter,
  selected,
  chosen,
  onFilter,
  keptAs,
  onKeep,
  madeFrom,
  request,
  onAsk,
  onGuide,
}: {
  target: string;
  variant: string;
  /// Counts the times the library's files have changed, so that what is offered is asked again.
  turn: number;
  filter: Filtering;
  /// How much the view on screen kept, once it has answered.
  selected: Selected | null;
  /// The thing that is selected on the page, which a form can stay near.
  chosen: string | null;
  onFilter: (next: Filtering) => void;
  /// What the saved view on screen is called, when what is on screen came from one.
  keptAs: string;
  /// Keeps what is on screen as a saved view of that title.
  onKeep: (title: string) => void;
  /// The words the saved view on screen was made from, when it was made by asking.
  madeFrom: string | null;
  /// What was last asked for in words, and how far the agent has got with it.
  request: Asked | null;
  /// Asks for a view in words.
  onAsk: (words: string) => void;
  onGuide: (topic: string) => void;
}) {
  // The title a view is being kept under, while the person is asked for it.
  const [title, setTitle] = useState<string | null>(null);
  const [offered, setOffered] = useState<Selectable | null>(null);
  // The way being filled in. It becomes the filter only once it says something that can be asked.
  const [way, setWay] = useState<Way>(wayOf(filter.select));
  const [query, setQuery] = useState("query" in filter.select ? filter.select.query : "");
  const [words, setWords] = useState("");
  const asking = request?.stage === "asking";
  useEffect(() => {
    let stale = false;
    call<Selectable>("selectable", { target, variant })
      .then((answer) => !stale && setOffered(answer))
      .catch(() => !stale && setOffered(null));
    return () => {
      stale = true;
    };
  }, [target, variant, turn]);

  const select = (next: Select) => onFilter({ ...filter, select: next });
  const form: Form = "form" in filter.select ? filter.select.form : {};
  const say = (said: Partial<Form>) => select({ form: { ...form, ...said } });
  const choose = (next: Way) => {
    setWay(next);
    // Until the new way says something, the view is of everything again.
    select(next === "query" && query.trim() ? { query } : { form: {} });
  };

  return (
    <div id="filter">
      <span className="ways" role="radiogroup" aria-label="How the things are chosen">
        {WAYS.map(({ way: each, title }) => (
          <label key={each}>
            <input type="radio" checked={way === each} onChange={() => choose(each)} /> {title}
          </label>
        ))}
      </span>
      <span className="kept" aria-live="polite">
        {selected && (
          <>
            <strong>{selected.kept}</strong> of {selected.of} things
            {selected.around > 0 && <>, and {selected.around} around them</>}
          </>
        )}
      </span>
      <label title="In a picture: draw what is one link away as well, faded">
        <input
          type="checkbox"
          checked={filter.around}
          onChange={(e) => onFilter({ ...filter, around: e.target.checked })}
        />{" "}
        and what is around them
      </label>
      <button
        title="Choose again from nothing"
        onClick={() => {
          setQuery("");
          setWay("form");
          onFilter({ select: { form: {} }, around: false });
        }}
      >
        Clear
      </button>
      {title === null ? (
        <button
          id="keep-view"
          title="Keep this filter, and the view it is shown in, under a title: it is then listed under Views"
          onClick={() => setTitle(keptAs)}
        >
          Keep as a view…
        </button>
      ) : (
        <form
          className="keeping"
          onSubmit={(e) => {
            e.preventDefault();
            if (!title.trim()) return;
            onKeep(title.trim());
            setTitle(null);
          }}
        >
          <input
            id="keep-view-title"
            autoFocus
            value={title}
            placeholder="What the view is called"
            onChange={(e) => setTitle(e.target.value)}
          />
          <button id="keep-view-go" className="go" disabled={!title.trim()}>
            Keep
          </button>
          <button type="button" onClick={() => setTitle(null)}>
            Cancel
          </button>
        </form>
      )}
      <button
        className="help"
        title="How to: filtering"
        aria-label="The guide: filtering"
        onClick={() => onGuide(way === "words" ? "asking-for-a-view" : "filtering")}
      >
        ?
      </button>

      {way === "form" && offered && (
        <Boxes offered={offered} form={form} chosen={chosen} onSay={say} />
      )}
      {way === "query" && (
        <form
          className="asked"
          onSubmit={(e) => {
            e.preventDefault();
            if (query.trim()) select({ query });
          }}
        >
          <textarea
            aria-label="A SPARQL SELECT"
            rows={4}
            spellCheck={false}
            placeholder={"SELECT ?e WHERE {\n  ?e a default:…\n}"}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && (e.metaKey || e.ctrlKey))
                e.currentTarget.form?.requestSubmit();
            }}
          />
          <button disabled={!query.trim()} title="Keep the things the query names as ?e">
            Run
          </button>
        </form>
      )}
      {way === "words" && (
        <form
          className="asked"
          onSubmit={(e) => {
            e.preventDefault();
            if (words.trim() && !asking) onAsk(words.trim());
          }}
        >
          <textarea
            id="ask-words"
            aria-label="What you want to see, in your own words"
            rows={2}
            placeholder="Say what you want to see: every service nobody owns"
            value={words}
            onChange={(e) => setWords(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && (e.metaKey || e.ctrlKey))
                e.currentTarget.form?.requestSubmit();
            }}
          />
          <button
            id="ask-go"
            disabled={!words.trim() || asking}
            title="Claude Code finds the filter that says it, and keeps it as a view of your own"
          >
            Ask
          </button>
          <p id="ask-said" className="soft small" aria-live="polite">
            {asking
              ? "Asking Claude Code. It takes a minute or so, and the view opens when it is kept."
              : request?.said}
          </p>
        </form>
      )}
      {way === "viewpoint" && offered && (
        <label className="boxes">
          Viewpoint{" "}
          <select
            value={"viewpoint" in filter.select ? filter.select.viewpoint : ""}
            onChange={(e) => e.target.value && select({ viewpoint: e.target.value })}
          >
            <option value="">
              {offered.viewpoints.length > 0 ? "Choose…" : "None on this library applies"}
            </option>
            {offered.viewpoints.map((viewpoint) => (
              <option key={viewpoint.id} value={viewpoint.id} title={viewpoint.about ?? undefined}>
                {viewpoint.title} ({viewpoint.things})
              </option>
            ))}
          </select>
        </label>
      )}
      {madeFrom && (
        <p id="made-from" className="soft small" title="The words this view was made from">
          Asked for as: <q>{madeFrom}</q>
        </p>
      )}
      {selected?.warnings.map((warning) => (
        <p key={warning} className="warning">
          {warning}
        </p>
      ))}
    </div>
  );
}

/// One box that adds to a list of names, with each name chosen so far beside it to take away.
function Names({
  title,
  among,
  chosen,
  onChosen,
}: {
  title: string;
  among: string[];
  chosen: string[];
  onChosen: (next: string[]) => void;
}) {
  return (
    <span className="names">
      <label>
        {title}{" "}
        <select value="" onChange={(e) => e.target.value && onChosen([...chosen, e.target.value])}>
          <option value="">{chosen.length > 0 ? "and…" : "any"}</option>
          {among
            .filter((name) => !chosen.includes(name))
            .map((name) => (
              <option key={name}>{name}</option>
            ))}
        </select>
      </label>
      {chosen.map((name) => (
        <Chip key={name} onRemove={() => onChosen(chosen.filter((other) => other !== name))}>
          {name}
        </Chip>
      ))}
    </span>
  );
}

/// Something chosen, with the way to take it away again.
function Chip({ children, onRemove }: { children: React.ReactNode; onRemove: () => void }) {
  return (
    <span className="chip">
      {children}
      <button title="Take this away" aria-label="Take this away" onClick={onRemove}>
        ×
      </button>
    </span>
  );
}

/// The boxes: what a thing is, what it says, what it is linked by, and what it is near.
function Boxes({
  offered,
  form,
  chosen,
  onSay,
}: {
  offered: Selectable;
  form: Form;
  chosen: string | null;
  onSay: (said: Partial<Form>) => void;
}) {
  const [says, setSays] = useState(form.says ?? "");
  useEffect(() => setSays(form.says ?? ""), [form.says]);
  const [link, setLink] = useState<{ which: "has" | "lacks"; name: string; end: End }>({
    which: "has",
    name: "",
    end: "either",
  });
  const linked = (which: "has" | "lacks"): LinkAsked[] => form[which] ?? [];
  const short = (id: string) => id.slice(id.lastIndexOf("#") + 1);
  return (
    <div className="boxes">
      <Names
        title="Class"
        among={offered.classes.map((offer) => offer.name)}
        chosen={form.classes ?? []}
        onChosen={(classes) => onSay({ classes })}
      />
      <Names
        title="Package"
        among={offered.packages}
        chosen={form.packages ?? []}
        onChosen={(packages) => onSay({ packages })}
      />
      <label>
        Says{" "}
        <input
          type="search"
          value={says}
          placeholder="part of a name or a value"
          onChange={(e) => setSays(e.target.value)}
          onBlur={() => says !== (form.says ?? "") && onSay({ says })}
          onKeyDown={(e) => e.key === "Enter" && onSay({ says })}
        />
      </label>
      <span className="names">
        <label>
          Link{" "}
          <select
            aria-label="Has the link or lacks it"
            value={link.which}
            onChange={(e) => setLink({ ...link, which: e.target.value as "has" | "lacks" })}
          >
            <option value="has">has</option>
            <option value="lacks">lacks</option>
          </select>
        </label>
        <select
          aria-label="Which link"
          value={link.name}
          onChange={(e) => setLink({ ...link, name: e.target.value })}
        >
          <option value="">which…</option>
          {offered.links.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
        <select
          aria-label="At which end"
          value={link.end}
          onChange={(e) => setLink({ ...link, end: e.target.value as End })}
        >
          {ENDS.map(({ end, title }) => (
            <option key={end} value={end}>
              {title}
            </option>
          ))}
        </select>
        <button
          disabled={!link.name}
          title="Add this to what is asked of each thing"
          onClick={() => {
            const add = { link: link.name, end: link.end };
            onSay({ [link.which]: [...linked(link.which), add] });
            setLink({ ...link, name: "" });
          }}
        >
          Add
        </button>
        {(["has", "lacks"] as const).flatMap((which) =>
          linked(which).map((each, at) => (
            <Chip
              key={`${which} ${each.link} ${each.end}`}
              onRemove={() => onSay({ [which]: linked(which).filter((_, i) => i !== at) })}
            >
              {which} {each.link} {ENDS.find(({ end }) => end === (each.end ?? "either"))?.title}
            </Chip>
          )),
        )}
      </span>
      <span className="names">
        {form.near ? (
          <Chip onRemove={() => onSay({ near: undefined, steps: undefined })}>
            near {short(form.near)}
          </Chip>
        ) : (
          <button
            disabled={!chosen}
            title={
              chosen
                ? "Keep only the selected thing and what is near it"
                : "Select a thing first: then only it and what is near it can be kept"
            }
            onClick={() => chosen && onSay({ near: chosen, steps: form.steps ?? 1 })}
          >
            Near what is selected
          </button>
        )}
        {form.near && (
          <label>
            within{" "}
            <select
              value={form.steps ?? 1}
              onChange={(e) => onSay({ steps: Number(e.target.value) })}
            >
              {[1, 2, 3].map((steps) => (
                <option key={steps} value={steps}>
                  {steps} {steps === 1 ? "link" : "links"}
                </option>
              ))}
            </select>
          </label>
        )}
      </span>
    </div>
  );
}
