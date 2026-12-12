// The properties pane (DESIGN.md §5.4): what is selected. What it is, its properties with the file
// that says each, and its links out and in, each a click away. All of it is the bench's answer to
// `thing`; this draws it.

import {
  call,
  type Kind,
  type Linked,
  type Offers,
  type Source,
  type Thing,
  type ThingDetails,
  type ThingVersions,
} from "./bench";
import { Details } from "./Compare";
import { AddToModel, AddToSchema, EditClass, EditElement, Take, Value, type Change } from "./Edit";
import type { Propose } from "./selection";

// Where something is said, under what is said: whose it is, and the file. The whole path is a hover
// away.
function Where({ said }: { said: Source }) {
  if (!said.file)
    return (
      <div
        className="where soft small"
        title="Gulliver holds this as one whole, so the file is not known"
      >
        file not known
      </div>
    );
  return (
    <div className="where soft small" title={`${said.where}: ${said.file}`}>
      <span className={`chip ${said.where}`}>{said.where}</span> {said.file.split("/").pop()}{" "}
      <a
        className="show-file"
        title="Show this file in the computer's file manager"
        onClick={() => call("reveal", { file: said.file }).catch(() => {})}
      >
        Show file
      </a>
    </div>
  );
}

// What became of the selected thing since the version it is set beside, as `thing` says it.
function Since({ versions }: { versions: ThingVersions }) {
  const became = versions.change;
  if (!became) return null;
  return (
    <div id="since" className={became.change}>
      <span className={`became ${became.change}`}>{became.change}</span>{" "}
      <span className="soft small">since {versions.against}</span>
      <Details details={became.details} />
    </div>
  );
}

function Links({
  title,
  links,
  onChoose,
  onTake,
}: {
  title: string;
  links: Linked[];
  onChoose: (id: string) => void;
  /// With Edit on, for the links that can be taken away: takes one.
  onTake?: (link: Linked) => void;
}) {
  return (
    <>
      <h3>
        {title} ({links.length})
      </h3>
      {links.length === 0 ? (
        <p className="soft small">none</p>
      ) : (
        <table>
          <tbody>
            {links.map((l, i) => (
              <tr key={i}>
                <td className="name">{l.name}</td>
                <td>
                  <a onClick={() => onChoose(l.id)}>{l.label}</a>
                  {l.kind && <span className="soft small"> {l.kind}</span>}
                  {onTake && <Take what="Take this link away" onTake={() => onTake(l)} />}
                  <Where said={l} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );
}

export function Properties({
  selected,
  problem,
  kind,
  things,
  offers,
  propose,
  onChange,
  onChoose,
  onOpen,
  onAround,
  onClose,
  onGuide,
  onRead,
}: {
  selected: ThingDetails | null;
  problem: string;
  /// Whether the open target is a schema or a model.
  kind: Kind | null;
  /// The open target's things, to write an id's last part.
  things: Thing[];
  /// What can be added or set: there when Edit is on.
  offers: Offers | null;
  /// Asks the bench for an element's id.
  propose: Propose;
  onChange: (change: Change) => void;
  onChoose: (id: string) => void;
  /// A thing of another target: an element's class, in its schema.
  onOpen: (target: string, id: string) => void;
  onAround: () => void;
  onClose: () => void;
  onGuide: (topic: string) => void;
  /// Opens a text that mentions the thing.
  onRead: (name: string) => void;
}) {
  const element = selected?.kind === "element" && offers ? selected : null;
  // A change names a thing by the last part of its id, as its file does.
  const short = (id: string) => things.find((thing) => thing.id === id)?.short ?? id;
  const set = (name: string, values: string[]) =>
    element && onChange({ do: "set-property", id: element.short, property: name, values });
  return (
    <aside id="properties" aria-label="Properties">
      <div className="head">
        <h2>Properties</h2>
        <span>
          <button
            className="help"
            title="How to: selecting"
            aria-label="The guide: selecting"
            onClick={() => onGuide("selecting")}
          >
            ?
          </button>
          {(selected || problem) && (
            <button
              className="close"
              title="Select nothing"
              aria-label="Select nothing"
              onClick={onClose}
            >
              ×
            </button>
          )}
        </span>
      </div>
      {problem && <p className="problem">{problem}</p>}
      {!selected && !problem && (
        <p className="soft">
          Nothing is selected. Click a box in the picture, or a thing in the list on the left.
        </p>
      )}
      {!selected && offers && kind === "model" && (
        <AddToModel offers={offers} propose={propose} onChange={onChange} />
      )}
      {!selected && offers && kind === "schema" && (
        <AddToSchema offers={offers} onChange={onChange} />
      )}
      {selected && (
        <>
          <h1>{selected.name}</h1>
          <Since versions={selected.versions} />
          <p className="what">
            {/* An element says its class, a click away where its schema is on the library; a class has none to say. */}
            {!selected.class ? (
              `A ${selected.kind}`
            ) : selected.class.target ? (
              <>
                A{" "}
                <a
                  title={`Show ${selected.class.name} in its schema`}
                  onClick={() => onOpen(selected.class!.target!, selected.class!.id)}
                >
                  {selected.class.name}
                </a>
              </>
            ) : (
              `A ${selected.class.name}`
            )}
            {" in "}
            {selected.package ? (
              <>
                the package <strong>{selected.package}</strong>
              </>
            ) : (
              "no package"
            )}
            <br />
            <code title={selected.id}>{selected.short}</code>
          </p>
          {selected.about && <p>{selected.about}</p>}
          <p>
            <button onClick={onAround} title="A picture of this and what is linked to it">
              Look around it
            </button>
          </p>
          <p className="soft small">
            Said in{" "}
            {selected.files.length ? selected.files.join(", ") : "a file Gulliver does not name"}.
          </p>
          <h3>Properties ({selected.properties.length})</h3>
          {selected.properties.length === 0 ? (
            <p className="soft small">none</p>
          ) : (
            <table>
              <tbody>
                {selected.properties.map((p, i) => (
                  <tr key={i} title={p.about ?? undefined}>
                    <td className="name">
                      {p.name}
                      {p.from && (
                        <span
                          className="soft small"
                          title={`It has this because it is a kind of ${p.from}`}
                        >
                          {" "}
                          from {p.from}
                        </span>
                      )}
                    </td>
                    <td>
                      {p.to ? (
                        <a onClick={() => onChoose(p.to!.id)}>{p.to.label}</a>
                      ) : element ? (
                        <Value
                          key={p.value}
                          value={p.value}
                          onSet={(value) =>
                            set(
                              p.name,
                              element.properties
                                .filter((other) => other.name === p.name)
                                .map((other) => (other === p ? value : other.value)),
                            )
                          }
                        />
                      ) : (
                        p.value
                      )}
                      {element && !p.to && (
                        <Take
                          what="Take this value away"
                          onTake={() =>
                            onChange({
                              do: "take-value",
                              id: element.short,
                              property: p.name,
                              value: p.value,
                            })
                          }
                        />
                      )}
                      {p.note && <span className="soft small"> {p.note}</span>}
                      <Where said={p} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <Links
            title="Links out"
            links={selected.out}
            onChoose={onChoose}
            onTake={
              element
                ? (link) =>
                    onChange({
                      do: "unlink",
                      source: element.short,
                      property: link.name,
                      target: short(link.id),
                    })
                : undefined
            }
          />
          <Links title="Links in" links={selected.in} onChoose={onChoose} />
          {selected.mentioned.length > 0 && (
            <section id="mentioned">
              <h3>Mentioned in ({selected.mentioned.length})</h3>
              <ul>
                {selected.mentioned.map((mention, i) => (
                  <li key={i}>
                    <a onClick={() => onRead(mention.text)}>{mention.title}</a>
                    <span className="soft small"> line {mention.line}</span>
                  </li>
                ))}
              </ul>
            </section>
          )}
          {element && offers && (
            <EditElement
              key={element.id}
              selected={element}
              offers={offers}
              propose={propose}
              onChange={onChange}
            />
          )}
          {selected.kind === "class" && offers && (
            <EditClass key={selected.id} selected={selected} offers={offers} onChange={onChange} />
          )}
        </>
      )}
    </aside>
  );
}
