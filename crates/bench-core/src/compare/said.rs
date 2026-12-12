//! What every thing of a schema or a model says, as one version of the library reads it: what
//! two versions are compared by.

use crate::Error;
use crate::change::Heading;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use crate::views::in_full;
use bench_view::Row;
use std::collections::{BTreeSet, HashMap};

/// Every description a schema gives its classes.
const DESCRIPTIONS: &str = "SELECT ?class ?about WHERE { ?class rdfs:comment ?about }";

/// Everything one thing says: enough to tell whether two readings of it are the same.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

/// What every thing of a schema or a model says in one reading of the library.
#[derive(Debug, Default)]
pub struct Said {
    /// What each thing says, by its id.
    pub things: HashMap<String, Words>,
    /// The ids a thing had before it was renamed, the latest first, by the id it has now: what
    /// the change files that renamed it record.
    pub was: HashMap<String, Vec<String>>,
}

/// Reads which of the things had other ids, from the files of the target that renamed them.
fn renamed(
    kernel: &mut Kernel,
    target: &Target,
    things: &HashMap<String, Words>,
) -> HashMap<String, Vec<String>> {
    let files = kernel.parts(target).unwrap_or_default();
    let recorded = files.iter().flat_map(|file| Heading::read(file).was);
    let before: HashMap<String, String> = recorded.collect();
    let mut was = HashMap::new();
    for id in things.keys() {
        let namespace = &id[..id.len() - short(id).len()];
        // Each id is followed back once: a file may say an id was one it has since become.
        let mut ids = vec![short(id)];
        while let Some(earlier) = ids.last().and_then(|id| before.get(*id))
            && !ids.contains(&earlier.as_str())
        {
            ids.push(earlier);
        }
        if ids.len() > 1 {
            let earlier = ids[1..]
                .iter()
                .map(|earlier| format!("{namespace}{earlier}"));
            was.insert(id.clone(), earlier.collect());
        }
    }
    was
}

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
        let was = renamed(kernel, target, &said);
        Ok(Said { things: said, was })
    }
}
