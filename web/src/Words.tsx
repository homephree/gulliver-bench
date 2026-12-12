// A view that is words and not a picture (DESIGN.md §5.2): the text, where every thing says what
// it says, and the tables. The text arrives section by section, the tables whole, each thing saying what became of it
// and the answer saying what it was set beside; this sets them on the page, marks what is
// selected, and says what was chosen.

import type { Against, Change, Tables as TablesOf, Text } from "./bench";

const MARKED = {
  added: "Added in this variant",
  changed: "Changed in this variant",
  removed: "Removed in this variant",
};

// The sign beside a thing the variant added or changed.
export function Sign({ mark }: { mark: Change | null | undefined }) {
  if (!mark) return null;
  return (
    <span className={`sign ${mark}`} title={MARKED[mark]} aria-label={MARKED[mark]}>
      {mark === "added" ? "+" : "•"}
    </span>
  );
}

const CHANGED = { added: "Added", changed: "Changed", removed: "Removed" };

// What became of a thing, shown as the answer says the difference is shown: a word where it is
// shown in full, a sign where it is not.
function Became({ change, against }: { change: Change | null; against: Against | null }) {
  if (!change || !against) return null;
  if (against.marking === "signs") return <Sign mark={change} />;
  const title = `${CHANGED[change]}, compared with ${against.variant}`;
  return (
    <span className={`became ${change}`} title={title}>
      {change}
    </span>
  );
}

export function Words({
  text,
  chosen,
  onChoose,
}: {
  text: Text;
  chosen: string | null;
  onChoose: (id: string) => void;
}) {
  const against = text.versions.against;
  return (
    <article id="words">
      {text.sections.map((p) => (
        <section key={p.title}>
          <h2>{p.title}</h2>
          {p.things.map((t) => (
            <div
              key={t.id}
              className={`thing${chosen === t.id ? " on" : ""}${t.change ? ` ${t.change}` : ""}`}
              data-thing={t.id}
            >
              <h3>
                {t.was_name && <del>{t.was_name}</del>}{" "}
                <a onClick={() => onChoose(t.id)}>{t.name}</a>
                <Became change={t.change} against={against} />
                {t.class && <span className="soft"> {t.class}</span>}
              </h3>
              <dl>
                {t.says.map((line, i) => (
                  <div key={i} className={line.change ?? ""}>
                    <dt>{line.name}</dt>
                    <dd>
                      {line.to ? (
                        <a onClick={() => onChoose(line.to!)}>{line.value}</a>
                      ) : (
                        line.value
                      )}
                    </dd>
                  </div>
                ))}
              </dl>
              <ul className="sentences">
                {t.links.map((link, i) => (
                  <li key={i} className={link.change ?? ""} title={link.name}>
                    {link.words} <a onClick={() => onChoose(link.to)}>{link.to_name}</a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </section>
      ))}
      {text.sections.length === 0 && (
        <p className="soft">
          {against?.marking === "full"
            ? `Nothing here differs from ${against.variant}.`
            : "There is nothing here yet."}
        </p>
      )}
    </article>
  );
}

export function Tables({
  tables,
  chosen,
  onChoose,
}: {
  tables: TablesOf;
  chosen: string | null;
  onChoose: (id: string) => void;
}) {
  const against = tables.versions.against;
  return (
    <article id="tables">
      {tables.tables.map((table) => (
        <section key={table.name}>
          <h2>
            {table.id ? <a onClick={() => onChoose(table.id!)}>{table.name}</a> : table.name}
            <Became change={table.change} against={against} />
            <span className="soft small"> {table.rows.length}</span>
          </h2>
          {table.rows.length === 0 ? (
            <p className="soft small">No {tables.row} of its own.</p>
          ) : (
            <table>
              <thead>
                <tr>
                  <th>{tables.row}</th>
                  {table.columns.map((column) => (
                    <th key={column}>{column}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {table.rows.map((row, i) => (
                  <tr
                    key={i}
                    className={`${!table.id && chosen === row.id ? "on" : ""} ${row.change ?? ""}`}
                    onClick={() => row.id && onChoose(row.id)}
                  >
                    <th>
                      {row.was_name && <del>{row.was_name}</del>} {row.name}
                      <Became change={row.change} against={against} />
                    </th>
                    {row.cells.map((cell, j) => (
                      <td key={j}>
                        {row.was.length > 0 && row.was[j] !== cell ? (
                          <>
                            {row.was[j] && <del>{row.was[j]}</del>} <ins>{cell}</ins>
                          </>
                        ) : (
                          cell
                        )}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      ))}
      {tables.tables.length === 0 && <p className="soft">There is nothing here yet.</p>}
    </article>
  );
}
