//! Ids that clash. A variant that gives a new element an id another variant gives one too says
//! nothing wrong on its own. Adopted, common has an element of that id, and the other variant's
//! element is then that element: two things have become one, and nothing says so. Adopting looks
//! for it first.

use crate::change::ids::{self, Elsewhere};
use crate::change::{self, parts_of};
use crate::kernel::{self, Kernel, ModelPart};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::variant::{self, Variant};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use ts_rs::TS;

/// What to do when the variant gives a new element an id that another variant gives one too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum IfClash {
    /// Write nothing, and list the ids.
    #[default]
    Stop,
    /// Adopt all the same: the other variant's element is then common's.
    Adopt,
}

/// An id the variant gives a new element, which another variant gives a new element too.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Clash {
    /// The model the elements are in, as a command takes it.
    pub target: String,
    /// The id both give.
    pub id: String,
    /// The other variants that give it, of those the person can read.
    pub variants: Vec<String>,
}

/// Returns the parts of each model the variant's shared change files hold, in the order they
/// are read.
fn models(shared: &Path) -> BTreeMap<String, Vec<ModelPart>> {
    let mut models: BTreeMap<String, Vec<ModelPart>> = BTreeMap::new();
    let files = variant::change_files(shared).into_iter();
    let of_models = files
        .filter(|file| change::target_of(file).is_some_and(|target| target.kind == Kind::Model));
    for part in of_models.filter_map(|file| kernel::read_model(&file).ok()) {
        models.entry(part.id.clone()).or_default().push(part);
    }
    models
}

/// Returns every id common's files of a model declare. A model common does not have has none.
fn declared(common: &mut Kernel, target: &Target) -> BTreeSet<String> {
    let parts = parts_of(common, target, kernel::read_model).unwrap_or_default();
    let elements = parts.into_iter().flat_map(|part| part.elements);
    elements.map(|element| element.id).collect()
}

/// Finds the ids a shared variant gives new elements that another variant the person can read
/// gives a new element too.
pub(super) fn clashes(
    project: &Project,
    person: &str,
    common: &mut Kernel,
    name: &str,
    shared: &Path,
) -> Vec<Clash> {
    let variant = Variant::Named(name.to_string());
    let mut clashes = Vec::new();
    for (id, parts) in models(shared) {
        let target = Target {
            kind: Kind::Model,
            id,
        };
        let commons = declared(common, &target);
        let elsewhere = Elsewhere::read(project, person, &target, &variant);
        let mut new: Vec<&str> = ids::standing(&parts).into_keys().collect();
        new.retain(|id| !commons.contains(*id));
        new.sort_unstable();
        for id in new {
            let variants = elsewhere.with(id);
            if !variants.is_empty() {
                clashes.push(Clash {
                    target: target.to_string(),
                    id: id.to_string(),
                    variants,
                });
            }
        }
    }
    clashes
}
