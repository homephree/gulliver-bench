// The properties pane (DESIGN.md §5.4): what is selected. What it is, its properties with the file
// that says each, and its links out and in, each a click away. All of it is the bench's answer to
// `thing`; this draws it.

import type { Linked, Source, ThingDetails } from "./bench";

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
      <span className={`chip ${said.where}`}>{said.where}</span> {said.file.split("/").pop()}
    </div>
  );
}

function Links({
  title,
  links,
  onChoose,
}: {
  title: string;
  links: Linked[];
  onChoose: (id: string) => void;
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
  onChoose,
  onOpen,
  onAround,
  onClose,
  onGuide,
}: {
  selected: ThingDetails | null;
  problem: string;
  onChoose: (id: string) => void;
  /// A thing of another target: an element's class, in its schema.
  onOpen: (target: string, id: string) => void;
  onAround: () => void;
  onClose: () => void;
  onGuide: (topic: string) => void;
}) {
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
      {selected && (
        <>
          <h1>{selected.name}</h1>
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
                      {p.to ? <a onClick={() => onChoose(p.to!.id)}>{p.to.label}</a> : p.value}
                      {p.note && <span className="soft small"> {p.note}</span>}
                      <Where said={p} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <Links title="Links out" links={selected.out} onChoose={onChoose} />
          <Links title="Links in" links={selected.in} onChoose={onChoose} />
        </>
      )}
    </aside>
  );
}
