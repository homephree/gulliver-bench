// The guide's reader (DESIGN.md §9): the list of topics, or one topic. The text is the bench's;
// this only shows it.

import { useEffect, useState } from "react";
import { call, type Topic, type Topics, type TopicSummary } from "./bench";
import { markdown } from "./markdown";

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
  useEffect(() => {
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", keys);
    return () => window.removeEventListener("keydown", keys);
  }, [onClose]);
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
            <div className="prose" dangerouslySetInnerHTML={{ __html: markdown(open.body) }} />
          )}
        </article>
      </div>
    </div>
  );
}
