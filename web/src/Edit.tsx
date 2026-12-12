// The forms Edit puts in the properties pane (DESIGN.md §5.5). Each sends one change; what can be
// chosen in them is the bench's answer to `offers`, and whether a change may be made is the bench's
// to say.

import { useEffect, useState, type ReactNode } from "react";
import type { Offers, ThingDetails } from "./bench";
import type { Propose } from "./selection";

/// One change, as `change` takes it: `do` names the operation.
export type Change = { do: string } & Record<string, unknown>;
type Send = (change: Change) => void;

/// A value that is typed over and set with Return.
export function Value({ value, onSet }: { value: string; onSet: (value: string) => void }) {
  const [typed, setTyped] = useState(value);
  return (
    <input
      className="value"
      value={typed}
      title="Type a new value and press Return"
      onChange={(e) => setTyped(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Enter" && typed !== value) onSet(typed);
        if (e.key === "Escape") setTyped(value);
      }}
    />
  );
}

/// The × that takes one value or link away.
export function Take({ what, onTake }: { what: string; onTake: () => void }) {
  return (
    <button className="take" title={what} aria-label={what} onClick={onTake}>
      ×
    </button>
  );
}

function Form({ title, go, onGo, children }: FormProps) {
  return (
    <form
      className="edit"
      onSubmit={(e) => {
        e.preventDefault();
        onGo();
      }}
    >
      <h3>{title}</h3>
      {children}
      <button className="go">{go}</button>
    </form>
  );
}
type FormProps = { title: string; go: string; onGo: () => void; children: ReactNode };

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label>
      <span>{label}</span>
      {children}
    </label>
  );
}

function Choice({ value, choices, none, onChoice }: ChoiceProps) {
  return (
    <select value={value} onChange={(e) => onChoice(e.target.value)}>
      {none !== undefined && <option value="">{none}</option>}
      {choices.map(([name, title]) => (
        <option key={name} value={name}>
          {title}
        </option>
      ))}
    </select>
  );
}
type ChoiceProps = {
  value: string;
  choices: [string, string][];
  none?: string;
  onChoice: (value: string) => void;
};

const text = (set: (value: string) => void) => ({
  onChange: (e: { target: { value: string } }) => set(e.target.value),
});
const classes = (offers: Offers): [string, string][] =>
  offers.classes.map((c) => [c.name, `${c.name} (${c.package})`]);

/// How long after the last key the bench is asked for an id, in milliseconds.
const PAUSE = 200;

/// The id of an element: what the bench proposes for its class and name, until the person writes
/// one of their own.
function useId(propose: Propose, type: string, name: string, renaming?: string) {
  const [proposed, setProposed] = useState(renaming ?? "");
  const [written, setWritten] = useState<string | null>(null);
  useEffect(() => {
    if (!type) return;
    let stale = false;
    const ask = () =>
      propose({ class: type, name, renaming }).then(
        (id) => {
          if (!stale) setProposed(id);
        },
        () => {},
      );
    const waiting = setTimeout(ask, PAUSE);
    return () => {
      stale = true;
      clearTimeout(waiting);
    };
    // `propose` is made anew each time the page is drawn, and asks the same.
  }, [type, name, renaming]);
  return { id: written ?? proposed, setId: setWritten, proposed };
}

/// The form that gives the selected element another class, and the one that gives it another id.
function Identity({ selected, offers, propose, onChange }: OfElement) {
  const now = selected.class?.name ?? "";
  const [type, setType] = useState(now);
  const { id, setId, proposed } = useId(propose, now, selected.name, selected.short);
  return (
    <>
      <Form
        title="Its class"
        go="Change the class"
        onGo={() => onChange({ do: "change-class", id: selected.short, class: type })}
      >
        <Field label="Class">
          <Choice value={type} choices={classes(offers)} onChoice={setType} />
        </Field>
      </Form>
      <Form
        title="Its id"
        go="Rename"
        onGo={() => onChange({ do: "rename", id: selected.short, to: id })}
      >
        <Field label="Id">
          <input value={id} title="What links to it follows it" {...text(setId)} />
        </Field>
        {proposed !== id && (
          <button type="button" title="Use the id the bench proposes" onClick={() => setId(null)}>
            Use {proposed}
          </button>
        )}
      </Form>
    </>
  );
}
type OfElement = OfSelected & { propose: Propose };

/// What can be done to the selected element: give it a value, link it, remove it, and give it
/// another class or id.
export function EditElement({ selected, offers, propose, onChange }: OfElement) {
  const values = offers.properties.filter((p) => !p.link);
  const links = offers.properties.filter((p) => p.link);
  const [property, setProperty] = useState("");
  const [value, setValue] = useState("");
  const [link, setLink] = useState("");
  const [target, setTarget] = useState("");
  const id = selected.short;
  const to = links.find((p) => p.name === link)?.to ?? [];
  // A property that may have several values keeps those it has; any other is replaced.
  const held = (name: string) =>
    values.find((p) => p.name === name)?.many
      ? selected.properties.filter((p) => p.name === name).map((p) => p.value)
      : [];
  return (
    <>
      <Form
        title="Set a property"
        go="Set"
        onGo={() =>
          onChange({ do: "set-property", id, property, values: [...held(property), value] })
        }
      >
        <Field label="Property">
          <Choice
            value={property}
            none="choose…"
            choices={values.map((p) => [p.name, `${p.name}: ${p.holds}`])}
            onChoice={setProperty}
          />
        </Field>
        <Field label="Value">
          <input value={value} {...text(setValue)} />
        </Field>
      </Form>
      <Form
        title="Link it"
        go="Link"
        onGo={() => onChange({ do: "link", source: id, property: link, target })}
      >
        <Field label="By">
          <Choice
            value={link}
            none="choose…"
            choices={links.map((p) => [p.name, `${p.name} → ${p.holds}`])}
            onChoice={(name) => {
              setLink(name);
              setTarget("");
            }}
          />
        </Field>
        <Field label="To">
          <Choice
            value={target}
            none="choose…"
            choices={to.map((t) => [t.id, `${t.name} (${t.class})`])}
            onChoice={setTarget}
          />
        </Field>
      </Form>
      <p>
        <button
          title="Remove this element, and the links to it"
          onClick={() => onChange({ do: "remove-element", id })}
        >
          Remove {selected.name}
        </button>
      </p>
      <Identity selected={selected} offers={offers} propose={propose} onChange={onChange} />
    </>
  );
}
type OfSelected = { selected: ThingDetails; offers: Offers; onChange: Send };

/// What can be done to the selected class: describe it, give it a property, say what one allows.
export function EditClass({ selected, offers, onChange }: OfSelected) {
  const [about, setAbout] = useState(selected.about ?? "");
  const [name, setName] = useState("");
  const [range, setRange] = useState("string");
  const [required, setRequired] = useState(false);
  const [multivalued, setMultivalued] = useState(false);
  const [description, setDescription] = useState("");
  const holds: [string, string][] = [...offers.values.map((v): [string, string] => [v, v])];
  const property = { class: selected.short, range, required, multivalued };
  return (
    <>
      <Form
        title="Describe it"
        go="Describe"
        onGo={() => onChange({ do: "describe", name: selected.short, description: about })}
      >
        <textarea value={about} rows={3} {...text(setAbout)} />
      </Form>
      <Form
        title="A property"
        go="Add the property"
        onGo={() => onChange({ do: "add-property", ...property, name, description })}
      >
        <Field label="Name">
          <input value={name} list="has" {...text(setName)} />
          <datalist id="has">
            {offers.properties.map((p) => (
              <option key={p.name} value={p.name} />
            ))}
          </datalist>
        </Field>
        <Field label="Holds">
          <Choice value={range} choices={[...holds, ...classes(offers)]} onChoice={setRange} />
        </Field>
        <label className="tick">
          <input
            type="checkbox"
            checked={required}
            onChange={(e) => setRequired(e.target.checked)}
          />{" "}
          must be there
        </label>
        <label className="tick">
          <input
            type="checkbox"
            checked={multivalued}
            onChange={(e) => setMultivalued(e.target.checked)}
          />{" "}
          may be several
        </label>
        <Field label="What it is for">
          <input value={description} {...text(setDescription)} />
        </Field>
        <button
          type="button"
          title="Change what a property this class already has may hold"
          onClick={() => onChange({ do: "allow", ...property, property: name })}
        >
          Set what it allows
        </button>
      </Form>
    </>
  );
}

/// What can be added to a model when nothing is selected: an element, or one that was removed.
export function AddToModel({ offers, propose, onChange }: Adding) {
  const [type, setType] = useState("");
  const [name, setName] = useState("");
  const { id, setId, proposed } = useId(propose, type, name);
  return (
    <>
      <Form
        title="Add an element"
        go="Add"
        onGo={() =>
          onChange({ do: "add-element", id, class: type, properties: name ? { name: [name] } : {} })
        }
      >
        <Field label="Class">
          <Choice value={type} none="choose…" choices={classes(offers)} onChoice={setType} />
        </Field>
        <Field label="Name">
          <input value={name} {...text(setName)} />
        </Field>
        <Field label="Id">
          <input
            value={id}
            title="Proposed from the class and the name. Write another if you like."
            {...text(setId)}
          />
        </Field>
        {proposed !== id && (
          <button type="button" title="Use the id the bench proposes" onClick={() => setId(null)}>
            Use {proposed}
          </button>
        )}
      </Form>
      {offers.removed.length > 0 && (
        <div className="edit">
          <h3>Removed</h3>
          {offers.removed.map((gone) => (
            <p key={gone}>
              <code>{gone}</code>{" "}
              <button onClick={() => onChange({ do: "put-back", id: gone })}>Put back</button>
            </p>
          ))}
        </div>
      )}
    </>
  );
}

type Adding = { offers: Offers; propose: Propose; onChange: Send };

/// What can be added to a schema when nothing is selected: a class, a link type, an allowed value.
export function AddToSchema({ offers, onChange }: { offers: Offers; onChange: Send }) {
  const [name, setName] = useState("");
  const [inPackage, setInPackage] = useState("");
  const [kindOf, setKindOf] = useState("");
  const [description, setDescription] = useState("");
  const [link, setLink] = useState("");
  const [source, setSource] = useState("");
  const [target, setTarget] = useState("");
  const [list, setList] = useState("");
  const [value, setValue] = useState("");
  return (
    <>
      <Form
        title="Add a class"
        go="Add"
        onGo={() =>
          onChange({
            do: "add-class",
            name,
            package: inPackage || null,
            extends: kindOf ? [kindOf] : [],
            description: description || null,
          })
        }
      >
        <Field label="Name">
          <input value={name} {...text(setName)} />
        </Field>
        <Field label="Package">
          <input value={inPackage} list="packages" {...text(setInPackage)} />
          <datalist id="packages">
            {offers.packages.map((p) => (
              <option key={p} value={p} />
            ))}
          </datalist>
        </Field>
        <Field label="A kind of">
          <Choice value={kindOf} none="nothing" choices={classes(offers)} onChoice={setKindOf} />
        </Field>
        <Field label="What it is">
          <input value={description} {...text(setDescription)} />
        </Field>
      </Form>
      <Form
        title="Add a link type"
        go="Add"
        onGo={() =>
          onChange({ do: "add-link-type", name: link, source: [source], target: [target] })
        }
      >
        <Field label="Name">
          <input value={link} {...text(setLink)} />
        </Field>
        <Field label="From">
          <Choice value={source} none="choose…" choices={classes(offers)} onChoice={setSource} />
        </Field>
        <Field label="To">
          <Choice value={target} none="choose…" choices={classes(offers)} onChoice={setTarget} />
        </Field>
      </Form>
      <Form
        title="Add an allowed value"
        go="Add"
        onGo={() => onChange({ do: "add-allowed-value", list, value })}
      >
        <Field label="List">
          <input value={list} {...text(setList)} />
        </Field>
        <Field label="Value">
          <input value={value} {...text(setValue)} />
        </Field>
      </Form>
    </>
  );
}
