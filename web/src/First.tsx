// A project's first page: what it is, where its things are, and the guide's topics.

import type { Library as Listed, ProjectSummary, TopicSummary } from "./bench";

const plural = (n: number, one: string, many = one + "s") => `${n} ${n === 1 ? one : many}`;

export function First({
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
