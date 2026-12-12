// A sentence of the bench's, shown (DESIGN.md §8). The bench writes the names it speaks of
// between backticks, for a terminal and an agent to read; here each is set as code.

import { Fragment } from "react";

export function Said({ text }: { text: string }) {
  // Splitting on a group keeps what the group matched: every second piece is a name.
  const pieces = text.split(/`([^`]+)`/);
  return (
    <>
      {pieces.map((piece, i) =>
        i % 2 === 1 ? <code key={i}>{piece}</code> : <Fragment key={i}>{piece}</Fragment>,
      )}
    </>
  );
}
