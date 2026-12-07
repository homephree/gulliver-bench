//! What is on the library, as a person reads it: every schema and model with the files that make it
//! up, and, for one of them, its things grouped by package (DESIGN.md §5.3). A class's package is
//! what its schema says; an element's package is its class's.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::project::Project;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::Path;
use ts_rs::TS;

/// What things with no package are listed under.
pub const NO_PACKAGE: &str = "No package";

/// Which file a part of the library is. Gulliver keeps each file of a schema or model as a part,
/// and a query's `GRAPH ?g` names the part that says something as `gulliver:model/<id>/<number>`:
/// the number is the file's place among the id's files. A model that takes something back is held
/// as one whole, with no file to name.
#[derive(Default)]
pub struct Parts {
    known: HashMap<(bool, String), Vec<String>>,
}

impl Parts {
    /// The file a part's name stands for, as the project shows it.
    pub fn file(&mut self, project: &Project, kernel: &mut Kernel, part: &str) -> Option<String> {
        let (kind, rest) = part.strip_prefix("gulliver:")?.split_once('/')?;
        let (id, number) = rest.rsplit_once('/')?;
        let schema = match kind {
            "schema" => true,
            "model" => false,
            _ => return None,
        };
        let files = self
            .known
            .entry((schema, id.to_string()))
            .or_insert_with(|| {
                kernel
                    .parts(schema, id)
                    .unwrap_or_default()
                    .iter()
                    .map(|path| project.shown(path))
                    .collect()
            });
        files.get(number.parse::<usize>().ok()?).cloned()
    }
}

/// Whether something on the library is a schema or a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Kind {
    Schema,
    Model,
}

impl Kind {
    /// Returns the kind that the flag `schema` stands for, where a function passes one.
    pub fn of(schema: bool) -> Kind {
        if schema { Kind::Schema } else { Kind::Model }
    }
}

impl fmt::Display for Kind {
    /// Writes the kind as a target does: `schema` or `model`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::Schema => "schema",
            Kind::Model => "model",
        })
    }
}

/// Reads a target as commands take it, `schema:@id` or `model:@id`, into whether it is a schema
/// and its id.
///
/// # Errors
///
/// [`Error::Invalid`] when the text is not written as a target.
pub fn target(text: &str) -> Result<(bool, &str), Error> {
    match text.split_once(":@") {
        Some(("schema", id)) if !id.is_empty() => Ok((true, id)),
        Some(("model", id)) if !id.is_empty() => Ok((false, id)),
        _ => Err(Error::Invalid(format!(
            "`{text}` is not a target. A target is a schema or a model on the library, with its \
             kind: `schema:@id` or `model:@id`. `library` lists them."
        ))),
    }
}

/// Every test file under a directory, in name order.
fn test_files(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            test_files(&path, found);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.ends_with(".test.yaml")
                    || name.ends_with(".test.yml")
                    || name.ends_with(".test.json")
            })
        {
            found.push(path);
        }
    }
}

/// What `library` answers: what is on the library.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Library {
    /// Every schema and model on the library.
    pub ids: Vec<LibraryEntry>,
    /// Common's test files, in name order, as the project shows them.
    pub tests: Vec<String>,
    /// One line for each file the library selects that could not be read.
    pub skipped: Vec<String>,
}

/// One schema or model on the library.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct LibraryEntry {
    pub kind: Kind,
    /// Its id, without the `@`.
    pub id: String,
    /// How a command names it: `schema:@id` or `model:@id`.
    pub target: String,
    /// The files that make it up, as the project shows them.
    pub files: Vec<String>,
    /// The ids of the schemas a model is written against. A schema has none.
    pub schemas: Vec<String>,
}

/// Lists the library: its schemas and models with their files, common's tests, and any file that
/// could not be read.
///
/// # Errors
///
/// [`Error::Project`] when Gulliver cannot read the library.
pub fn listed(project: &Project, kernel: &Kernel) -> Result<Library, Error> {
    let listing = kernel.listing()?;
    let ids = listing
        .entries
        .into_iter()
        .map(|listed| LibraryEntry {
            target: format!("{}:@{}", listed.kind, listed.id),
            files: listed
                .files
                .iter()
                .map(|file| project.shown(file))
                .collect(),
            kind: listed.kind,
            id: listed.id,
            schemas: listed.schemas,
        })
        .collect();
    let mut tests = Vec::new();
    test_files(&project.tests, &mut tests);
    Ok(Library {
        ids,
        tests: tests.iter().map(|path| project.shown(path)).collect(),
        skipped: listing.skipped,
    })
}

const CLASSES: &str = "SELECT ?class ?package WHERE { ?class a rdfs:Class . OPTIONAL { ?class \
    gul:package ?package } } ORDER BY ?class";
/// Every element with its class, its class's package, and its name if it has a property called
/// `name`.
const ELEMENTS: &str = r#"SELECT ?element ?class ?package ?name WHERE {
  ?element a ?class . ?class a rdfs:Class .
  OPTIONAL { ?class gul:package ?package }
  OPTIONAL { ?element ?says ?name . FILTER(isLiteral(?name) && REGEX(STR(?says), "[#/]name$")) }
} ORDER BY ?element"#;

/// What `contents` answers: one schema's classes, or one model's elements, by package.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Contents {
    /// The target that was asked about.
    pub target: String,
    pub kind: Kind,
    /// The target's id, without its kind or the `@`.
    pub id: String,
    /// How many things there are in all.
    pub count: usize,
    /// The packages in name order, then what has no package.
    pub packages: Vec<Package>,
}

/// The things of one package.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Package {
    pub name: String,
    /// Whether this holds the things that have no package, and so is no package of the schema's.
    pub unpackaged: bool,
    /// Its things, in name order.
    pub things: Vec<Thing>,
}

/// One class or element, as a list names it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Thing {
    /// Its id in full.
    pub id: String,
    /// The last part of its id.
    pub short: String,
    /// An element's `name`, if it has one. Otherwise the last part of the id.
    pub name: String,
    /// An element's class, by the last part of the class's id. For a class, the word `class`.
    pub class: String,
}

/// Lists one schema's classes, or one model's elements, grouped by package: packages in name
/// order, the things in each in name order, and what has no package last.
///
/// # Errors
///
/// [`Error::Invalid`] when `named` is not a target, [`Error::NotFound`] when it is not on the
/// library, and [`Error::Project`] when Gulliver cannot read it.
pub fn contents(kernel: &mut Kernel, named: &str) -> Result<Contents, Error> {
    let (schema, id) = target(named)?;
    let table = kernel.select(schema, id, if schema { CLASSES } else { ELEMENTS })?;
    let mut packages: BTreeMap<(bool, String), Vec<Thing>> = BTreeMap::new();
    let mut seen = HashSet::new();
    for row in &table.rows {
        let cell = |at: usize| row.get(at).and_then(|cell| cell.as_deref());
        let Some(thing) = cell(0) else { continue };
        if !seen.insert(thing) {
            continue;
        }
        let (class, package, name) = if schema {
            ("class", cell(1), None)
        } else {
            (cell(1).map(short).unwrap_or_default(), cell(2), cell(3))
        };
        let key = (package.is_none(), package.unwrap_or(NO_PACKAGE).to_string());
        packages.entry(key).or_default().push(Thing {
            id: thing.to_string(),
            short: short(thing).to_string(),
            name: name.unwrap_or(short(thing)).to_string(),
            class: class.to_string(),
        });
    }
    let count = packages.values().map(Vec::len).sum();
    let packages = packages
        .into_iter()
        .map(|((unpackaged, name), mut things)| {
            things.sort_by(|a, b| a.name.cmp(&b.name));
            Package {
                name,
                unpackaged,
                things,
            }
        })
        .collect();
    Ok(Contents {
        target: named.to_string(),
        kind: Kind::of(schema),
        id: id.to_string(),
        count,
        packages,
    })
}
