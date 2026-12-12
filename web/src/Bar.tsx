// The bar across the top: the project, back and forward, the variant on screen, Edit, the
// variant's changes, what it is compared with, Find, and the way to another project and the guide.
// Everything it offers is what the bench answered; what a person chooses is the workspace's to do.

import type { ProjectSummary, VariantSummary } from "./bench";
import { Find } from "./Find";
import { Variants } from "./Variants";

export function Bar({
  project,
  trail,
  variants,
  variant,
  edit,
  against,
  onHome,
  onVariant,
  onNewVariant,
  onEdit,
  onChanges,
  onAgainst,
  onDifferences,
  onGo,
  onStart,
  onGuide,
}: {
  project: ProjectSummary;
  /// Back and forward along where the person has been.
  trail: { step: (by: number) => void; canBack: boolean; canForward: boolean };
  variants: VariantSummary[];
  /// The version on screen: common, or a variant.
  variant: string;
  edit: boolean;
  /// The version what is on screen is compared with, or nothing.
  against: string;
  onHome: () => void;
  onVariant: (name: string) => void;
  /// Makes a variant. Resolves to why it could not be made, or to nothing when it was.
  onNewVariant: (name: string, about: string) => Promise<string | null>;
  onEdit: (on: boolean) => void;
  onChanges: () => void;
  onAgainst: (name: string) => void;
  onDifferences: () => void;
  /// Goes to a thing Find found.
  onGo: (target: string, id: string) => void;
  onStart: () => void;
  onGuide: () => void;
}) {
  // The version on screen, as the bench lists it: whether it has changes, and what it can be
  // compared with.
  const current = variants.find((known) => known.name === variant);
  const comparable = current?.compare_with ?? [];
  return (
    <header id="bar">
      <a id="project" title="This project's first page" onClick={onHome}>
        {project.title}
      </a>
      <span id="trail">
        <button
          title="Back to what you were looking at (⌘[)"
          aria-label="Back"
          disabled={!trail.canBack}
          onClick={() => trail.step(-1)}
        >
          ◀
        </button>
        <button
          title="Forward again (⌘])"
          aria-label="Forward"
          disabled={!trail.canForward}
          onClick={() => trail.step(1)}
        >
          ▶
        </button>
      </span>
      <Variants variants={variants} variant={variant} onVariant={onVariant} onNew={onNewVariant} />
      <label id="edit" title="Make changes. They go into a variant; common is not touched.">
        <input type="checkbox" checked={edit} onChange={(e) => onEdit(e.target.checked)} /> Edit
      </label>
      <button
        id="list-changes"
        title="This variant's changes, and what the check says of them"
        disabled={!current?.lists_changes}
        onClick={onChanges}
      >
        Changes
      </button>
      <span id="compare">
        <select
          id="against"
          aria-label="Compare with"
          title="Mark on the picture what this version added, changed and removed, compared with another"
          value={against}
          onChange={(e) => onAgainst(e.target.value)}
        >
          <option value="">Compare with…</option>
          {comparable.map((name) => (
            <option key={name} value={name}>
              {name}
            </option>
          ))}
        </select>
        <button
          id="list-differences"
          title="Everything that differs, and what the check says of each"
          disabled={!against}
          onClick={onDifferences}
        >
          Differences
        </button>
      </span>
      <Find variant={variant} onGo={onGo} />
      <span className="who">
        <span
          id="person"
          title="Who you are here: your changes will be kept in a folder under this name."
        >
          {project.person}
        </span>
        <button id="start" title="Open another project, or make a new one" onClick={onStart}>
          Open…
        </button>
        <button className="help" title="How to: the guide" aria-label="The guide" onClick={onGuide}>
          ?
        </button>
      </span>
    </header>
  );
}
