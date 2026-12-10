//! Gulliver's check of what a change touches (DESIGN.md §4.3, "Checked every time"). A failure
//! does not stop the work; it is shown.

use crate::Error;
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use serde::Serialize;
use ts_rs::TS;

/// One thing Gulliver's check finds wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Failure {
    /// The schema or model that was checked, as a target.
    pub target: String,
    /// What is wrong, in Gulliver's words.
    pub message: String,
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
        failures.extend(found.into_iter().map(|message| Failure {
            target: target.to_string(),
            message,
        }));
    }
    Ok(failures)
}
