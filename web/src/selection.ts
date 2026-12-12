// What is selected, as the bench says it is, and with Edit on what the bench offers to add or set.

import { useEffect, useState } from "react";
import { call, type Offers, type Suggested, type ThingDetails } from "./bench";

/// A thing, by the schema or model it is in and its id.
export interface About {
  target: string;
  id: string;
}

/// The selected thing's details, or why they could not be had.
export function useSelected(about: About | null, variant: string, against: string, turn: number) {
  const [selected, setSelected] = useState<{ thing: ThingDetails | null; problem: string }>({
    thing: null,
    problem: "",
  });
  const key = about ? `${about.target} ${about.id}` : "";
  useEffect(() => {
    if (!about) {
      setSelected({ thing: null, problem: "" });
      return;
    }
    let stale = false;
    const beside = against ? { against } : {};
    call<ThingDetails>("thing", { ...about, variant, ...beside }).then(
      (thing) => {
        if (!stale) setSelected({ thing, problem: "" });
      },
      (e) => {
        if (!stale) setSelected({ thing: null, problem: String(e) });
      },
    );
    return () => {
      stale = true;
    };
  }, [key, turn, variant, against]);
  return selected;
}

/// Asks the bench for an id for an element of a class and a name: for a new element, or with
/// `renaming`, for the element that has that id now.
export type Propose = (of: { class: string; name: string; renaming?: string }) => Promise<string>;

/// Makes the question `Propose` asks, of one model in one version.
export function proposing(target: string | null, variant: string): Propose {
  return async (of) => (await call<Suggested>("suggest-id", { target, variant, ...of })).id;
}

/// What can be added to a schema or model, and what the chosen thing may be given: asked for only
/// with Edit on.
export function useOffers(
  edit: boolean,
  target: string | null,
  chosen: string | null,
  variant: string,
  turn: number,
) {
  const [offers, setOffers] = useState<Offers | null>(null);
  useEffect(() => {
    setOffers(null);
    if (!edit || !target) return;
    let stale = false;
    const takes = { target, variant, ...(chosen ? { id: chosen } : {}) };
    call<Offers>("offers", takes).then(
      (offered) => {
        if (!stale) setOffers(offered);
      },
      () => {},
    );
    return () => {
      stale = true;
    };
  }, [edit, target, chosen, turn, variant]);
  return offers;
}
