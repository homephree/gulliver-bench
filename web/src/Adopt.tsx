// Adopting a shared variant into common (DESIGN.md §4.8): what the bench says adopting would do
// (common's tests on the variant, the files it would write, the proof), and then the doing of it.
// All of it is the bench's answer to `adopt`.

import { useState } from "react";
import { call, type Adopted, type How, type Outcome, type Tested } from "./bench";

/// How many of the statements that differ are shown. The answer holds them all.
const DIFFERENCES_SHOWN = 12;

/// What each outcome is, in a sentence.
const OUTCOME: Record<Outcome, string> = {
  adopted: "Adopted: common now says what the variant said.",
  ready: "Every test holds, and common's files as they would be say what the variant says.",
  "tests-unmet": "Nothing was written: one of common's tests does not hold in the variant.",
  "not-the-same":
    "Nothing was written: common's files as they would be do not say what the variant says.",
  "ids-clash":
    "Nothing was written: this variant gives a new element an id that another variant gives one too. Every test holds, and common's files as they would be say what the variant says.",
  "not-read":
    "Nothing was kept: common's library does not read a file this adds. Give the library file an entry for it, and adopt again.",
};

/// What is done to a file of common's, in a word.
const HOW: Record<How, string> = { merged: "changed", new: "new", replaced: "replaced" };

function Test({ test }: { test: Tested }) {
  return (
    <li className={`small ${test.outcome ?? "removed"}`}>
      <span className="outcome">{test.outcome ?? "removed"}</span> <code>{test.id}</code>{" "}
      {test.change && <span className="soft">{test.change} by the variant</span>}
      {test.detail && <div className="detail">{test.detail}</div>}
    </li>
  );
}

export function Adopt({
  variant,
  onAdopted,
  onGuide,
}: {
  variant: string;
  /// Called when the variant has been folded into common, and is gone.
  onAdopted: () => void;
  onGuide: (topic: string) => void;
}) {
  const [answer, setAnswer] = useState<Adopted | null>(null);
  const [problem, setProblem] = useState("");
  const adopt = (write: "no" | "yes", clash: "stop" | "adopt" = "stop") =>
    call<Adopted>("adopt", { variant, write, clash }).then(
      (adopted) => {
        setProblem("");
        setAnswer(adopted);
        if (adopted.outcome === "adopted") onAdopted();
      },
      (e) => setProblem(String(e)),
    );
  return (
    <section id="adopt">
      <h3>
        Adopt into common{" "}
        <a onClick={() => onGuide("adopting")} title="How to: adopting">
          ?
        </a>
      </h3>
      <button
        id="adopt-look"
        title="Run common's tests on this variant, and say what adopting it would write"
        onClick={() => adopt("no")}
      >
        {answer ? "Look again" : "What would adopting do?"}
      </button>
      {problem && <p className="problem">{problem}</p>}
      {answer && (
        <>
          <p
            className={answer.outcome === "ready" || answer.outcome === "adopted" ? "" : "problem"}
          >
            {OUTCOME[answer.outcome]}
          </p>
          <h4>Common's tests, on this variant</h4>
          <ul id="adopt-tests">
            {answer.tests.map((test) => (
              <Test key={`${test.file} ${test.id}`} test={test} />
            ))}
          </ul>
          {answer.files.length > 0 && (
            <>
              <h4>Common's files</h4>
              <ul id="adopt-files">
                {answer.files.map((file) => (
                  <li key={file.file} className="small">
                    <code>{file.file}</code> <span className="soft">{HOW[file.how]}</span>
                  </li>
                ))}
              </ul>
            </>
          )}
          {answer.unread.length > 0 && (
            <p className="problem small">
              Not read by the library: <code>{answer.unread.join(", ")}</code>
            </p>
          )}
          {answer.differs.length > 0 && (
            <ul id="adopt-differs">
              {answer.differs.slice(0, DIFFERENCES_SHOWN).map((differs, i) => (
                <li key={i} className="small">
                  <span className="soft">only {differs.only}:</span> <code>{differs.subject}</code>{" "}
                  <code>{differs.property}</code> <code>{differs.value}</code>
                </li>
              ))}
            </ul>
          )}
          {answer.clashes.length > 0 && (
            <>
              <h4>Ids another variant gives too</h4>
              <ul id="adopt-clashes">
                {answer.clashes.map((clash) => (
                  <li key={`${clash.target} ${clash.id}`} className="small">
                    <code>{clash.id}</code> <span className="soft">also in</span>{" "}
                    <strong>{clash.variants.join(", ")}</strong>
                  </li>
                ))}
              </ul>
              <p className="small">
                Adopted, each is one element with the other variant's. If they are two things,
                rename one first: select it, and <strong>Its id</strong>.
              </p>
            </>
          )}
          {answer.outcome === "ids-clash" && (
            <button
              id="adopt-all-the-same"
              title="Write common's files, and take this variant away. The other variant's element of each id is then common's"
              onClick={() => adopt("yes", "adopt")}
            >
              They are the same things: adopt <em>{variant}</em>
            </button>
          )}
          {answer.outcome === "ready" && (
            <button
              id="adopt-it"
              className="go"
              title="Write common's files, and take this variant away"
              onClick={() => adopt("yes")}
            >
              Adopt <em>{variant}</em> into common
            </button>
          )}
        </>
      )}
    </section>
  );
}
