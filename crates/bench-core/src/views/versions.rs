//! Which versions a view is of: the one it shows, the one it is set beside, and what differs
//! between them. Every answer of `view` says this, so that nothing about what is on screen has to
//! be remembered or worked out by whoever asked.

use super::{Ask, Beside, Show};
use crate::Error;
use crate::compare::{Comparison, ThingCompared};
use crate::variant::Variant;
use serde::Serialize;
use ts_rs::TS;

/// How much of the difference between two versions a view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Marking {
    /// Nothing in the view itself: what differs is only listed beside it. The matrix is so, for
    /// its cells count links and stand for no one thing.
    Listed,
    /// A sign on each thing that was added or changed, and no more: how a variant is shown when
    /// no comparison was asked for. Nothing that was removed is listed or drawn in.
    Signs,
    /// All of it, as a comparison shows it: what was added, changed and removed, with what was
    /// removed listed or drawn in, and what each thing said before.
    Full,
}

/// The version a view is set beside, and what differs.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Against {
    /// The version: `common`, or a variant's name. It is the one that was asked for as
    /// `against`; when none was, it is common.
    #[ts(as = "String")]
    pub variant: Variant,
    /// How much of the difference the view shows.
    pub marking: Marking,
    /// What became of each thing that differs, from this version to the one the view shows:
    /// what `compare` lists for the same target. It is all here whatever `marking` is.
    pub changes: Vec<ThingCompared>,
}

/// Which version a view shows, and what it is set beside.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Versions {
    /// The version that was read: `common`, or a variant's name.
    #[ts(as = "String")]
    pub variant: Variant,
    /// What it is set beside. Only common, asked for on its own, is set beside nothing.
    pub against: Option<Against>,
}

impl Versions {
    /// Says which versions a view is of: what was asked for, the version it was set beside, and
    /// the comparison of the two.
    pub fn of(ask: &Ask, beside: Option<&Beside>, comparison: &Comparison) -> Versions {
        let against = |beside: &Beside| Against {
            variant: beside.variant.clone(),
            marking: beside.marking,
            changes: comparison.things().to_vec(),
        };
        Versions {
            variant: ask.variant.clone(),
            against: beside.map(against),
        }
    }
}

impl Versions {
    /// Says that the view marks nothing itself, and what differs is only listed.
    pub fn only_listed(mut self) -> Versions {
        if let Some(against) = &mut self.against {
            against.marking = Marking::Listed;
        }
        self
    }
}

impl Ask {
    /// Returns the version the view is to be set beside, and how much of the difference it is to
    /// show. The version asked for as `against` is shown in full. With none asked for, the view
    /// that is only of changes is set beside common in full, and any other view of a variant is
    /// set beside common for its signs. `None` for common, asked for on its own.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such view.
    pub fn set_beside(&self) -> Result<Option<(Variant, Marking)>, Error> {
        let only_changes = matches!(self.view()?.show, Show::Changes(_));
        Ok(match (&self.against, &self.variant) {
            (Some(against), _) => Some((against.clone(), Marking::Full)),
            (None, _) if only_changes => Some((Variant::Common, Marking::Full)),
            (None, Variant::Named(_)) => Some((Variant::Common, Marking::Signs)),
            (None, Variant::Common) => None,
        })
    }
}
