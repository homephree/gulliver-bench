//! Gulliver's check of what a change touches (DESIGN.md §4.3, "Checked every time"). A failure
//! does not stop the work; it is shown.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use serde::Serialize;
use std::collections::HashSet;
use ts_rs::TS;

/// One thing Gulliver's check finds wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Failure {
    /// The schema or model that was checked, as a target.
    pub target: String,
    /// What is wrong, in Gulliver's words.
    pub message: String,
    /// The things of that schema or model the words name, to go to. Gulliver's check gives words
    /// and no place, so these are the ids found written in them, and there may be none.
    pub things: Vec<Mentioned>,
}

/// A thing that a failure's words name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Mentioned {
    /// Its id in full: what selecting it gives to `thing`.
    pub id: String,
    /// The last part of its id.
    pub name: String,
}

/// Finds the things a failure's words name: each word that is the id of a thing, once.
fn mentioned(message: &str, ids: &HashSet<String>) -> Vec<Mentioned> {
    let bare = |word: &str| -> String {
        let edge = |c: char| !(c.is_alphanumeric() || matches!(c, '/' | '#' | '_' | '-'));
        word.trim_matches(edge).to_string()
    };
    let mut found: Vec<Mentioned> = Vec::new();
    for id in message.split_whitespace().map(bare) {
        if ids.contains(&id) && found.iter().all(|thing| thing.id != id) {
            let name = short(&id).to_string();
            found.push(Mentioned { id, name });
        }
    }
    found
}

/// Returns what a change to a target can break: the target itself, and for a schema every model
/// written against it.
///
/// # Errors
///
/// [`Error::Project`] when Gulliver cannot list the library.
pub fn touched(kernel: &mut Kernel, target: &Target) -> Result<Vec<Target>, Error> {
    let mut all = vec![target.clone()];
    if target.kind == Kind::Schema {
        let uses = |listed: &crate::kernel::Listed| {
            listed.target.kind == Kind::Model && listed.schemas.contains(&target.id)
        };
        let listing = kernel.listing()?;
        let models = listing.entries.into_iter().filter(uses);
        all.extend(models.map(|listed| listed.target));
    }
    Ok(all)
}

/// Checks each target as Gulliver's `check` does, and returns everything found wrong.
///
/// # Errors
///
/// [`Error::NotFound`] when a target is not on the library.
pub fn check(kernel: &mut Kernel, targets: &[Target]) -> Result<Vec<Failure>, Error> {
    let mut failures = Vec::new();
    for target in targets {
        let found = kernel.check(target)?;
        if found.is_empty() {
            continue;
        }
        // A target the check faults may be one Gulliver cannot draw; its failures then name nothing.
        let things = kernel.view(target).map(|seen| seen.things);
        let ids: HashSet<String> = things.into_iter().flatten().map(|thing| thing.id).collect();
        failures.extend(found.into_iter().map(|message| Failure {
            target: target.to_string(),
            things: mentioned(&message, &ids),
            message,
        }));
    }
    Ok(failures)
}
