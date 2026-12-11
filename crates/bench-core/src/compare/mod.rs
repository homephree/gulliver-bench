//! Comparing two versions of the library (DESIGN.md §4.7): common and a variant, or two variants.
//! Each is read by Gulliver as it reads anything ([`Said`]), and the two readings of a schema or
//! a model are set side by side once, as a [`Comparison`]. Everything that shows a difference
//! reads that: the list and the checks `compare` answers (here), the picture ([`picture`]), and
//! the text and the tables ([`words`]).

mod comparison;
pub mod picture;
mod said;
pub mod words;

pub use bench_view::Change;
pub use comparison::{Comparison, Detail, ThingCompared, What};
pub use said::{Said, Words};

use crate::Error;
use crate::check::{self, Failure};
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What `compare` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The version to compare from: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub from: Variant,
    /// The version to compare to: `common`, or a variant's name. What it has that `from` has not
    /// is added.
    pub to: Variant,
    /// One schema or model to compare, with its kind. Without it, everything on the library.
    pub target: Option<Target>,
}

/// One schema or model in which something differs.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TargetCompared {
    /// The schema or model, as a command takes it.
    pub target: String,
    /// Whether it is a schema or a model.
    pub kind: Kind,
    /// Its id.
    pub id: String,
    /// The things that differ: added, then changed, then removed, each in name order.
    pub things: Vec<ThingCompared>,
}

/// What Gulliver's check finds wrong in one version and not in the other.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Checks {
    /// What is wrong only in the version compared from: the other put it right.
    pub only_from: Vec<Failure>,
    /// What is wrong only in the version compared to: it broke this.
    pub only_to: Vec<Failure>,
    /// How many things are wrong in both alike.
    pub both: usize,
}

/// What `compare` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Compared {
    /// The version compared from.
    pub from: String,
    /// The version compared to.
    pub to: String,
    /// Every schema and model in which something differs. Empty when the two say the same.
    pub targets: Vec<TargetCompared>,
    /// What the check finds wrong in one and not in the other.
    pub checks: Checks,
}

/// One version of the library, read: what every thing says, and what the check finds wrong.
pub struct Side {
    said: Vec<(Target, Said)>,
    failures: Vec<Failure>,
}

impl Side {
    /// Reads one version: every schema and model on the library, or only `target`.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when Gulliver cannot list the library.
    pub fn read(kernel: &mut Kernel, target: Option<&Target>) -> Result<Side, Error> {
        let listed = kernel.listing()?.entries.into_iter();
        let targets: Vec<Target> = listed
            .map(|listed| listed.target)
            .filter(|listed| target.is_none_or(|only| only == listed))
            .collect();
        let failures = check::check(kernel, &targets)?;
        // A schema or model that cannot be read says nothing here; the check says why.
        let read = |target: Target| {
            let said = Said::of(kernel, &target).unwrap_or_default();
            (target, said)
        };
        Ok(Side {
            said: targets.into_iter().map(read).collect(),
            failures,
        })
    }

    /// Returns what the things of one schema or model say in this version.
    fn of(&self, target: &Target) -> Option<&Said> {
        let found = self.said.iter().find(|(known, _)| known == target);
        found.map(|(_, said)| said)
    }
}

/// Sets two versions side by side.
pub fn between(ask: &Ask, from: &Side, to: &Side) -> Compared {
    let nothing = Said::default();
    let mut targets: Vec<&Target> = to.said.iter().map(|(target, _)| target).collect();
    let only_before = from.said.iter().map(|(target, _)| target);
    targets.extend(only_before.filter(|target| to.of(target).is_none()));
    let compared = |target: &Target| TargetCompared {
        target: target.to_string(),
        kind: target.kind,
        id: target.id.clone(),
        things: Comparison::between(
            from.of(target).unwrap_or(&nothing),
            to.of(target).unwrap_or(&nothing),
        )
        .things()
        .to_vec(),
    };
    let differing = targets.into_iter().map(compared);
    let missing_from = |these: &[Failure], those: &[Failure]| -> Vec<Failure> {
        let only = these.iter().filter(|failure| !those.contains(failure));
        only.cloned().collect()
    };
    let only_to = missing_from(&to.failures, &from.failures);
    Compared {
        from: ask.from.to_string(),
        to: ask.to.to_string(),
        targets: differing
            .filter(|target| !target.things.is_empty())
            .collect(),
        checks: Checks {
            both: to.failures.len() - only_to.len(),
            only_from: missing_from(&from.failures, &to.failures),
            only_to,
        },
    }
}
