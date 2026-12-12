//! The ids of a model's elements: one proposed for a new element, and which other variants have
//! taken an id. A person is offered an id and may write another.

use super::parts_of;
use crate::Error;
use crate::kernel::{self, ElementPart, Kernel, ModelPart};
use crate::library::Target;
use crate::project::Project;
use crate::variant::{self, COMMON, Folders, Variant};
use heck::ToKebabCase;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use ts_rs::TS;

/// How long the part of a proposed id that comes from the element's name may be.
const LONGEST: usize = 40;

/// What `suggest-id` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The model the element is to be in: `model:@id`.
    pub target: Target,
    /// The version the element is to be in: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub variant: Variant,
    /// The element's class, as the model writes it: `Service`, or `label:Name`.
    pub class: String,
    /// The element's name. Without it the id is numbered.
    #[serde(default)]
    pub name: String,
    /// The id of the element that is to be renamed, when the id is for one: the id it has is its
    /// own to keep, and is proposed again when it is already what would be proposed.
    #[serde(default)]
    pub renaming: Option<String>,
}

/// What `suggest-id` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Suggested {
    /// An id no element of the model has, here or in another variant the person can read: how
    /// the model's elements of that class begin theirs, then the name.
    pub id: String,
}

/// Returns the last part of a class's name: what follows its label.
fn bare(class: &str) -> &str {
    class.rsplit(':').next().unwrap_or(class)
}

/// Returns the elements a model's files leave it with, each with the classes it is of: what a
/// later file takes away is gone, and what it declares again is as it says.
pub(crate) fn standing(parts: &[ModelPart]) -> HashMap<&str, &[String]> {
    let mut standing: HashMap<&str, &[String]> = HashMap::new();
    for part in parts {
        for gone in &part.retract {
            standing.remove(gone.as_str());
        }
        for element in &part.elements {
            let types = standing.entry(&element.id).or_default();
            if types.is_empty() {
                *types = &element.types;
            }
        }
    }
    standing
}

/// Returns how the model's elements of a class begin their ids: what most of them write before
/// the first `-`. A class with no elements yet begins with its own name. `but` is an element
/// that is not counted: the one to be renamed, whose id may be from the class it was.
fn beginning(parts: &[ModelPart], class: &str, but: Option<&str>) -> String {
    let of_class = |types: &[String]| types.iter().any(|is| bare(is) == bare(class));
    let mut counted: HashMap<&str, usize> = HashMap::new();
    for (id, types) in standing(parts) {
        if let Some((begins, _)) = id.split_once('-')
            && of_class(types)
            && Some(id) != but
        {
            *counted.entry(begins).or_default() += 1;
        }
    }
    let most = counted
        .into_iter()
        .max_by_key(|(begins, count)| (*count, *begins));
    most.map_or_else(
        || bare(class).to_kebab_case(),
        |(begins, _)| begins.to_string(),
    )
}

/// Writes a name as the words of an id: lower case, `-` between, and no longer than [`LONGEST`].
fn words(name: &str) -> String {
    let written = name.to_kebab_case();
    let allowed = |c: &char| c.is_ascii_alphanumeric() || *c == '-';
    let mut kept = String::new();
    for word in written.split('-') {
        let word: String = word.chars().filter(allowed).collect();
        if word.is_empty() || kept.len() + word.len() >= LONGEST {
            continue;
        }
        if !kept.is_empty() {
            kept.push('-');
        }
        kept.push_str(&word);
    }
    kept
}

/// Proposes an id for a new element of a model, or for one that is to be renamed.
///
/// # Errors
///
/// [`Error::NotFound`] when the model is not on the library.
pub fn suggest(
    project: &Project,
    person: &str,
    kernel: &mut Kernel,
    ask: &Ask,
) -> Result<Suggested, Error> {
    let parts = parts_of(kernel, &ask.target, kernel::read_model)?;
    let elements: Vec<&ElementPart> = parts.iter().flat_map(|part| &part.elements).collect();
    let mut taken: BTreeSet<&str> = elements.iter().map(|element| element.id.as_str()).collect();
    let elsewhere = Elsewhere::read(project, person, &ask.target, &ask.variant);
    taken.extend(elsewhere.0.keys().map(String::as_str));
    if let Some(own) = &ask.renaming {
        taken.remove(own.as_str());
    }

    let begins = beginning(&parts, &ask.class, ask.renaming.as_deref());
    let named = words(&ask.name);
    let numbered = |number: usize| match (named.is_empty(), number) {
        (true, _) => format!("{begins}-{number}"),
        (false, 1) => format!("{begins}-{named}"),
        (false, _) => format!("{begins}-{named}-{number}"),
    };
    let free = (1..).map(numbered).find(|id| !taken.contains(id.as_str()));
    Ok(Suggested {
        id: free.unwrap_or(begins),
    })
}

/// The ids the other variants a person can read declare for a model's elements, each with the
/// variants that declare it.
pub(crate) struct Elsewhere(HashMap<String, BTreeSet<String>>);

impl Elsewhere {
    /// Reads the change files of every variant the person can read but `but`, shared and their
    /// own, for the elements of one model they declare. A file that cannot be read says nothing.
    pub(crate) fn read(project: &Project, person: &str, target: &Target, but: &Variant) -> Self {
        let mut declared: HashMap<String, BTreeSet<String>> = HashMap::new();
        let others = variant::list(project, person).variants.into_iter();
        let others = others.map(|other| other.name);
        for name in others.filter(|name| name != COMMON && &Variant::Named(name.clone()) != but) {
            let folders = Folders::of(project, person, &name);
            let files = [folders.shared, folders.mine];
            let files = files
                .iter()
                .flat_map(|folder| variant::change_files(folder));
            let parts = files.filter_map(|file| kernel::read_model(&file).ok());
            for element in parts
                .filter(|part| part.id == target.id)
                .flat_map(|part| part.elements)
            {
                declared.entry(element.id).or_default().insert(name.clone());
            }
        }
        Elsewhere(declared)
    }

    /// Returns the variants that declare an element of this id, in name order.
    pub(crate) fn with(&self, id: &str) -> Vec<String> {
        let variants = self.0.get(id).into_iter().flatten();
        variants.cloned().collect()
    }
}
