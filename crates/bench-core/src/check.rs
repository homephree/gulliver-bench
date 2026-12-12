//! Gulliver's check of what a change touches (DESIGN.md §4.3, "Checked every time"). A failure
//! does not stop the work; it is shown.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::saved::{self, ViewProblem};
use crate::texts::{self, TextProblem};
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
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

/// What `check` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// Which version to check: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    #[schemars(with = "Option<String>")]
    pub variant: Variant,
    /// One schema or model to check, with its kind: `schema:@id` or `model:@id`. Every schema
    /// and model of the version if not said.
    pub target: Option<Target>,
}

/// What `check` answers, and what a write is answered with: everything wrong in a version.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Checked {
    /// What Gulliver's check finds wrong in the schemas and models. Nothing wrong is an empty
    /// list.
    pub failures: Vec<Failure>,
    /// The links and pictures in the version's texts that point at nothing.
    pub texts: Vec<TextProblem>,
    /// What is wrong with the version's saved views: one that cannot be read, is of something
    /// that is not there, or selects by a name nothing answers to.
    pub views: Vec<ViewProblem>,
    /// The files of the version that Gulliver could not make sense of and passed over, each with
    /// why. What such a file was meant to say is not in the version.
    pub skipped: Vec<String>,
    /// Why the version cannot be read at all, when it cannot: what one of its files says cannot
    /// be carried out, and nothing else is checked until it is mended.
    pub unreadable: Option<String>,
}

impl Checked {
    /// Checks a version as it now stands, for whoever just wrote to it. A version Gulliver
    /// cannot read is an answer here and not an error: it is what the writer needs to be told.
    ///
    /// # Errors
    ///
    /// Any error of the check but [`Error::Project`], which becomes the answer.
    pub fn after_a_write(found: Result<Checked, Error>) -> Result<Checked, Error> {
        match found {
            Err(Error::Project(why)) => Ok(Checked {
                unreadable: Some(why),
                ..Checked::default()
            }),
            other => other,
        }
    }
}

/// Checks one schema or model of a version, or all of them, the links of its texts, and its
/// saved views.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when
/// Gulliver cannot read the version.
pub fn checked(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    ask: &Ask,
) -> Result<Checked, Error> {
    let listing = kernel.listing()?;
    let targets = match &ask.target {
        Some(target) => vec![target.clone()],
        None => {
            let all = listing.entries.into_iter();
            all.map(|listed| listed.target).collect()
        }
    };
    Ok(Checked {
        failures: check(kernel, &targets)?,
        texts: texts::check(project, kernel, person, &ask.variant)?,
        views: saved::check(project, kernel, person, &ask.variant),
        skipped: listing.skipped,
        unreadable: None,
    })
}
