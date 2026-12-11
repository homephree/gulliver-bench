//! What every thing of a schema or a model says, as one version of the library reads it: what
//! two versions are compared by.

use crate::Error;
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use crate::views::in_full;
use bench_view::Row;
use std::collections::{BTreeSet, HashMap};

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

/// Returns what one row of a thing says: the property's name, and its value or what it holds.
/// That a class's property may hold several is part of what it says.
fn line(row: Row) -> (String, String) {
    let value = if row.many {
        format!("{}, several", row.value)
    } else {
        row.value
    };
    (row.name, value)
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
        let whole = in_full(kernel, target)?;
        let mut said: HashMap<String, Words> = HashMap::new();
        for node in whole.graph.nodes {
            let rows = node.rows.into_iter();
            let words = Words {
                name: node.label,
                class: node.kind,
                says: rows.map(line).collect(),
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
