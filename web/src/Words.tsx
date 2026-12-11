// A view that is words and not a picture (DESIGN.md §5.2): the text, where every thing says what
// it says, and the tables. Both arrive from the bench whole; this sets them on the page, marks what
// is selected and what the variant changed, and says what was chosen.

import type { Change, Tables as TablesOf, Text } from "./bench";

export type Marks = Record<string, Change>;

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

// The word beside a thing that a comparison says was added, changed or removed.
function Became({ change, against }: { change: Change | null; against: string | null }) {
  if (!change) return null;
  return (
    <span className={`became ${change}`} title={`${CHANGED[change]}, compared with ${against}`}>
      {change}
    </span>
  );
}

export function Words({
  text,
  chosen,
  marks,
  onChoose,
}: {
  text: Text;
  chosen: string | null;
  marks: Marks;
  onChoose: (id: string) => void;
}) {
  return (
    <article id="words">
      {text.packages.map((p) => (
        <section key={p.name}>
          <h2>{p.name}</h2>
          {p.things.map((t) => (
            <div
              key={t.id}
              className={`thing${chosen === t.id ? " on" : ""}${t.change ? ` ${t.change}` : ""}`}
              data-thing={t.id}
            >
              <h3>
                {t.was_name && <del>{t.was_name}</del>}{" "}
                <a onClick={() => onChoose(t.id)}>{t.name}</a>
                {text.against ? (
                  <Became change={t.change} against={text.against} />
                ) : (
                  <Sign mark={marks[t.id]} />
                )}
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
                {t.links.map((link, i) => (
                  <div key={`link-${i}`} className={link.change ?? ""}>
                    <dt>{link.name}</dt>
                    <dd>
                      <a onClick={() => onChoose(link.to)}>{link.to_name}</a>
                    </dd>
                  </div>
                ))}
              </dl>
            </div>
          ))}
        </section>
      ))}
      {text.packages.length === 0 && (
        <p className="soft">
          {text.against
            ? `Nothing here differs from ${text.against}.`
            : "There is nothing here yet."}
        </p>
      )}
    </article>
  );
}

export function Tables({
  tables,
  chosen,
  marks,
  onChoose,
}: {
  tables: TablesOf;
  chosen: string | null;
  marks: Marks;
  onChoose: (id: string) => void;
}) {
  return (
    <article id="tables">
      {tables.tables.map((table) => (
        <section key={table.name}>
          <h2>
            {table.id ? <a onClick={() => onChoose(table.id!)}>{table.name}</a> : table.name}
            {table.id && <Sign mark={marks[table.id]} />}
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
                    onClick={() => onChoose(row.id)}
                  >
                    <th>
                      {row.was_name && <del>{row.was_name}</del>} {row.name}
                      {tables.against ? (
                        <Became change={row.change} against={tables.against} />
                      ) : (
                        !table.id && <Sign mark={marks[row.id]} />
                      )}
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
