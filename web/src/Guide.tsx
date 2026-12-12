// The guide's reader (DESIGN.md §9): the list of topics, or one topic. The text is the bench's;
// this only shows it.

import { useEffect, useState } from "react";
import { call, type Topic, type Topics, type TopicSummary } from "./bench";
import { useEscape } from "./escape";
import { esc, markdown } from "./markdown";

// A topic's text as HTML, with each other topic it names made a link to that topic. The guide
// names a topic by its title in italics: "see *Opening a project*".
function linked(body: string, topics: TopicSummary[]): string {
  const named = new Map(topics.map((t) => [esc(t.title), t.name]));
  return markdown(body).replace(/<em>([^<]+)<\/em>/g, (whole, title: string) => {
    const name = named.get(title);
    return name ? `<a data-topic="${esc(name)}">${title}</a>` : whole;
  });
}

export function Guide({
  topic,
  onTopic,
  onClose,
}: {
  topic: string | null;
  onTopic: (name: string | null) => void;
  onClose: () => void;
}) {
  const [topics, setTopics] = useState<TopicSummary[]>([]);
  const [open, setOpen] = useState<Topic | null>(null);
  const [problem, setProblem] = useState("");
  useEffect(() => {
    call<Topics>("guide").then(
      (g) => setTopics(g.topics),
      (e) => setProblem(String(e)),
    );
  }, []);
  useEffect(() => {
    setOpen(null);
    setProblem("");
    if (topic) call<Topic>("guide", { topic }).then(setOpen, (e) => setProblem(String(e)));
  }, [topic]);
  useEscape(onClose);
  // A click on a topic named in the text goes to it.
  const follow = (e: React.MouseEvent) => {
    const name = (e.target as Element).closest("a[data-topic]")?.getAttribute("data-topic");
    if (name) onTopic(name);
  };
  return (
    <div
      id="guide"
      role="dialog"
      aria-label="The guide"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="sheet">
        <nav aria-label="Topics">
          <h2>The guide</h2>
          <ul>
            {topics.map((t) => (
              <li key={t.name}>
                <a className={t.name === topic ? "on" : ""} onClick={() => onTopic(t.name)}>
                  {t.title}
                </a>
              </li>
            ))}
          </ul>
        </nav>
        <article>
          <button
            className="close"
            aria-label="Close the guide"
            title="Close (Esc)"
            onClick={onClose}
          >
            ×
          </button>
          {problem && <p className="problem">{problem}</p>}
          {!topic && (
            <>
              <h2>How to</h2>
              <ul className="topics">
                {topics.map((t) => (
                  <li key={t.name}>
                    <a onClick={() => onTopic(t.name)}>{t.title}</a>
                    {t.projects && <span className="soft"> · this project's</span>}
                    <br />
                    <span className="soft">{t.about}</span>
                  </li>
                ))}
              </ul>
            </>
          )}
          {open?.body && (
            <div
              className="prose"
              onClick={follow}
              dangerouslySetInnerHTML={{ __html: linked(open.body, topics) }}
            />
          )}
        </article>
      </div>
    </div>
  );
}
