//! What a variant did to each thing of a schema or a model, found by reading the thing in common
//! and in the variant and setting the two side by side. It is a small forerunner of the comparison
//! (DESIGN.md §4.7): it says that a thing was added or changed, not what changed in it, and it
//! does not list what was removed.

use crate::Error;
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use crate::views::{Fit, fitted};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use ts_rs::TS;

/// What a variant did to a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Mark {
    /// Common has no such thing.
    Added,
    /// Common has it, saying or linking to something else.
    Changed,
}

/// Every description a schema gives its classes.
const DESCRIPTIONS: &str = "SELECT ?class ?about WHERE { ?class rdfs:comment ?about }";

/// Everything one thing says: enough to tell whether two readings of it are the same.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// Its name.
    pub name: String,
    /// An element's class.
    pub class: Option<String>,
    /// Each property with its value: an element's, or what a class's holds.
    pub says: BTreeSet<(String, String)>,
    /// Each link that leaves it: its name and the thing it reaches.
    pub links: BTreeSet<(Option<String>, String)>,
    /// A class's descriptions.
    pub about: BTreeSet<String>,
}

/// What every thing of a schema or a model says in one reading of the library, by the thing's id.
#[derive(Debug, Default)]
pub struct Said(pub HashMap<String, Words>);

impl Said {
    /// Reads what every thing of a target says.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when
    /// Gulliver cannot read it.
    pub fn of(kernel: &mut Kernel, target: &Target) -> Result<Said, Error> {
        let whole = fitted(kernel, target, "name", Fit::ALL)?;
        let mut said: HashMap<String, Words> = HashMap::new();
        for node in whole.graph.nodes {
            let rows = node.rows.into_iter();
            let words = Words {
                name: node.label,
                class: node.kind,
                says: rows.map(|row| (row.name, row.value)).collect(),
                ..Words::default()
            };
            said.insert(node.id, words);
        }
        for link in whole.graph.links {
            if let Some(words) = said.get_mut(&link.from) {
                words.links.insert((link.label, link.to));
            }
        }
        if target.kind == Kind::Schema {
            for row in kernel.select(target, DESCRIPTIONS)?.rows {
                let mut cells = row.into_iter().flatten();
                if let (Some(class), Some(about)) = (cells.next(), cells.next())
                    && let Some(words) = said.get_mut(&class)
                {
                    words.about.insert(about);
                }
            }
        }
        Ok(Said(said))
    }
}

/// What a variant did to each thing of a target. A thing it left alone is not listed.
#[derive(Debug, Default)]
pub struct Marks(HashMap<String, Mark>);

impl Marks {
    /// Sets common's reading of a target beside a variant's.
    pub fn between(common: &Said, variant: &Said) -> Marks {
        let mark = |(id, words): (&String, &Words)| match common.0.get(id) {
            None => Some((id.clone(), Mark::Added)),
            Some(before) if before != words => Some((id.clone(), Mark::Changed)),
            Some(_) => None,
        };
        Marks(variant.0.iter().filter_map(mark).collect())
    }

    /// Returns what the variant did to a thing, by its id.
    pub fn of(&self, id: &str) -> Option<Mark> {
        self.0.get(id).copied()
    }
}
