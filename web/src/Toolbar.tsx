// The bar above the picture (DESIGN.md §5.2): which view of the open target, and what the person
// has set about it. Every selector and tick here is drawn from the bench's catalogue (`views`); the
// page has no list of its own.

import type { Catalogue, CatalogueView, Look, Picture } from "./bench";

export function Toolbar({
  catalogue,
  look,
  picture,
  from,
  onLook,
  onAdd,
  onGuide,
}: {
  catalogue: Catalogue;
  look: Look;
  picture: Picture | null;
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
          {catalogue.views.map((v) => (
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
    </header>
  );
}
