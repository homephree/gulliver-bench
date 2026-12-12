// The bar above the picture (DESIGN.md §5.2): which view of the open target, and what the person
// has set about it. Every selector and tick here is drawn from the bench's catalogue (`views`); the
// page has no list of its own.

import type {
  Asked,
  Catalogue,
  CatalogueView,
  Filter as Filtering,
  Look,
  Picture,
  Selected,
} from "./bench";
import { Filter } from "./Filter";

export function Toolbar({
  catalogue,
  look,
  picture,
  selected,
  variant,
  turn,
  chosen,
  from,
  onLook,
  onFilter,
  keptAs,
  onKeep,
  madeFrom,
  request,
  onAsk,
  onAdd,
  onGuide,
}: {
  catalogue: Catalogue;
  look: Look;
  picture: Picture | null;
  /// How much the view's filter kept, once the view has answered.
  selected: Selected | null;
  variant: string;
  /// Counts the times the library's files have changed.
  turn: number;
  /// The thing that is selected.
  chosen: string | null;
  /// The filter was set, changed, or taken off.
  onFilter: (next: Filtering | null) => void;
  /// What the saved view on screen is called, and what keeps what is on screen as one.
  keptAs: string;
  onKeep: (title: string) => void;
  /// The words the saved view on screen was made from, when it was made by asking.
  madeFrom: string | null;
  /// What was last asked for in words, and how far the agent has got with it.
  request: Asked | null;
  onAsk: (words: string) => void;
  /// The name of the thing a view that starts from one is starting from.
  from: string | null;
  onLook: (next: Look) => void;
  /// With Edit on, the way to what can be added.
  onAdd: (() => void) | null;
  onGuide: (topic: string) => void;
}) {
  const view: CatalogueView | undefined = catalogue.views.find((v) => v.name === look.view);
  const set = (name: string, value: string | boolean) =>
    onLook({ ...look, set: { ...look.set, [name]: value } });
  const containers = picture?.containers ?? [];
  // A view of what a query answers is offered while the filter is a query.
  const asked = !!look.filter && "query" in look.filter.select;
  const views = catalogue.views.filter((v) => !v.of_a_query || asked);
  return (
    <header id="toolbar">
      <strong>{catalogue.target.replace(":@", " ")}</strong>
      <label>
        View{" "}
        <select
          id="view"
          value={look.view}
          title={view?.about}
          onChange={(e) => onLook({ ...look, view: e.target.value, set: {}, shut: null })}
        >
          {views.map((v) => (
            <option key={v.name} value={v.name} title={v.about}>
              {v.title}
            </option>
          ))}
        </select>
      </label>
      {view?.focus && (
        <span className="from">
          from <strong>{from ?? "nothing yet"}</strong>
        </span>
      )}
      {view?.controls.map((c) => {
        const value = look.set[c.name] ?? c.starts;
        if (c.tick)
          return (
            <label key={c.name}>
              <input
                type="checkbox"
                checked={value === true}
                onChange={(e) => set(c.name, e.target.checked)}
              />{" "}
              {c.title}
            </label>
          );
        // An asked control's choices come with the picture; what is chosen stays on offer even when
        // the picture has gone.
        const choices = [...c.choices, ...(c.asked ? (picture?.choices[c.name] ?? []) : [])];
        if (!choices.some((choice) => choice.value === value))
          choices.push({ value: String(value), title: String(value) });
        return (
          <label key={c.name}>
            {c.title}{" "}
            <select value={String(value)} onChange={(e) => set(c.name, e.target.value)}>
              {choices.map((choice) => (
                <option key={choice.value} value={choice.value}>
                  {choice.title}
                </option>
              ))}
            </select>
          </label>
        );
      })}
      <label
        id="filtering"
        title="Show only some of the things: by what they are, by a query, or by a viewpoint"
      >
        <input
          type="checkbox"
          checked={!!look.filter}
          onChange={(e) =>
            onFilter(e.target.checked ? { select: { form: {} }, around: false } : null)
          }
        />{" "}
        Filter
      </label>
      <span className="buttons">
        {onAdd && (
          <button
            id="add"
            title="Add something new: the forms are in the properties pane"
            onClick={onAdd}
          >
            Add…
          </button>
        )}
        {containers.length > 0 && (
          <>
            <button
              title="Draw every container shut, as one box"
              onClick={() => onLook({ ...look, shut: containers })}
            >
              Shut all
            </button>
            <button
              title="Draw every container open"
              disabled={!picture?.shut.length}
              onClick={() => onLook({ ...look, shut: [] })}
            >
              Open all
            </button>
          </>
        )}
        <button
          className="help"
          title="How to: views"
          aria-label="The guide: views"
          onClick={() => onGuide("views")}
        >
          ?
        </button>
      </span>
      {look.filter && (
        <Filter
          target={look.target}
          variant={variant}
          turn={turn}
          filter={look.filter}
          selected={selected}
          chosen={chosen}
          onFilter={onFilter}
          keptAs={keptAs}
          onKeep={onKeep}
          madeFrom={madeFrom}
          request={request}
          onAsk={onAsk}
          onGuide={onGuide}
        />
      )}
    </header>
  );
}
