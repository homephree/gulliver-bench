// The variant selector in the bar (DESIGN.md §5.1): what is on screen, common or a variant, and
// the way to a new variant. The list is the bench's answer to `variants`.

import { useState } from "react";
import type { VariantSummary } from "./bench";

const whose = (variant: VariantSummary) =>
  [variant.shared && "shared", variant.mine && "yours"].filter(Boolean).join(", ");

export function Variants({
  variants,
  variant,
  onVariant,
  onNew,
}: {
  variants: VariantSummary[];
  variant: string;
  onVariant: (name: string) => void;
  /// Makes a variant. Resolves to why it could not be made, or to nothing when it was.
  onNew: (name: string, about: string) => Promise<string | null>;
}) {
  const [making, setMaking] = useState(false);
  const [name, setName] = useState("");
  const [about, setAbout] = useState("");
  const [problem, setProblem] = useState("");
  const on = variants.find((v) => v.name === variant);
  const make = async () => {
    const refused = await onNew(name, about);
    setProblem(refused ?? "");
    if (refused) return;
    setMaking(false);
    setName("");
    setAbout("");
  };
  return (
    <span id="variants">
      <select
        id="variant"
        aria-label="Variant"
        value={variant}
        title={on?.about}
        onChange={(e) => onVariant(e.target.value)}
      >
        {variants.map((v) => (
          <option key={v.name} value={v.name} title={v.about}>
            {v.name}
            {whose(v) && ` (${whose(v)})`}
          </option>
        ))}
      </select>
      <button title="Make a variant of your own" onClick={() => setMaking(!making)}>
        New variant…
      </button>
      {making && (
        <form
          id="new-variant"
          onSubmit={(e) => {
            e.preventDefault();
            make();
          }}
        >
          <label>
            Name <input value={name} autoFocus onChange={(e) => setName(e.target.value)} />
          </label>
          <label>
            What it is for <input value={about} onChange={(e) => setAbout(e.target.value)} />
          </label>
          <button className="go" disabled={!name}>
            Make it
          </button>
          {problem && <p className="problem">{problem}</p>}
        </form>
      )}
    </span>
  );
}
