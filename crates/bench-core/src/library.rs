//! What is on the library, as a person reads it: every schema and model with the files that make it
//! up, and, for one of them, its things grouped by package (DESIGN.md §5.3). A class's package is
//! what its schema says; an element's package is its class's.

use crate::Error;
use crate::compare::Comparison;
use crate::kernel::{Kernel, short};
use crate::project::Project;
use crate::variant::Variant;
use bench_view::Change;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::Path;
use std::str::FromStr;
use strum::{Display, EnumString};
use ts_rs::TS;

/// What things with no package are listed under.
pub const NO_PACKAGE: &str = "No package";

/// Which file a part of the library is. Gulliver keeps each file of a schema or model as a part,
/// and a query's `GRAPH ?g` names the part that says something as `gulliver:model/<id>/<number>`:
/// the number is the file's place among the id's files. A model that takes something back is held
/// as one whole, with no file to name.
#[derive(Default)]
pub struct Parts {
    known: HashMap<Target, Vec<String>>,
}

impl Parts {
    /// The file a part's name stands for, as the project shows it.
    pub fn file(&mut self, project: &Project, kernel: &mut Kernel, part: &str) -> Option<String> {
        let (kind, rest) = part.strip_prefix("gulliver:")?.split_once('/')?;
        let (id, number) = rest.rsplit_once('/')?;
        let of = Target {
            kind: kind.parse().ok()?,
            id: id.to_string(),
        };
        let files = self.known.entry(of.clone()).or_insert_with(|| {
            kernel
                .parts(&of)
                .unwrap_or_default()
                .iter()
                .map(|path| project.shown(path))
                .collect()
        });
        files.get(number.parse::<usize>().ok()?).cloned()
    }
}

/// Whether something on the library is a schema or a model. Written `schema` or `model`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, TS, Display, EnumString)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Kind {
    /// Classes, with their properties and the links between them.
    Schema,
    /// Elements, each of a class of the schemas the model is written against.
    Model,
}

impl Kind {
    /// Returns the word for one of the things a target of this kind holds: `class` or `element`.
    pub fn thing(self) -> &'static str {
        match self {
            Kind::Schema => "class",
            Kind::Model => "element",
        }
    }
}

/// A schema or a model on the library: what a command is asked about.
///
/// A target is written with its kind, `schema:@id` or `model:@id`, and that is how it is read from
/// a call and written in an answer:
///
/// ```
/// use bench_core::library::{Kind, Target};
///
/// let target: Target = "model:@corner-clinic".parse().unwrap();
/// assert_eq!((target.kind, target.id.as_str()), (Kind::Model, "corner-clinic"));
/// assert_eq!(target.to_string(), "model:@corner-clinic");
/// assert!("corner-clinic".parse::<Target>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(try_from = "String")]
pub struct Target {
    /// Whether it is a schema or a model.
    pub kind: Kind,
    /// Its id, without the `@`.
    pub id: String,
}

impl Target {
    /// Returns the target that is every model on the library together.
    pub fn all_models() -> Target {
        Target {
            kind: Kind::Model,
            id: crate::kernel::ALL_MODELS.to_string(),
        }
    }

    /// Whether this is every model on the library together.
    pub fn is_all_models(&self) -> bool {
        self.kind == Kind::Model && self.id == crate::kernel::ALL_MODELS
    }

    /// Returns the target that is the schema of this id.
    pub fn schema(id: &str) -> Target {
        Target {
            kind: Kind::Schema,
            id: id.to_string(),
        }
    }
}

impl fmt::Display for Target {
    /// Writes the target as a command takes it: `schema:@id` or `model:@id`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:@{}", self.kind, self.id)
    }
}

impl FromStr for Target {
    type Err = Error;

    /// Reads a target as a command takes it.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when the text is not written as a target.
    fn from_str(text: &str) -> Result<Target, Error> {
        let read = text.split_once(":@").and_then(|(kind, id)| {
            let kind = kind.parse().ok()?;
            (!id.is_empty()).then(|| Target {
                kind,
                id: id.to_string(),
            })
        });
        read.ok_or_else(|| {
            Error::Invalid(format!(
                "`{text}` is not a target. A target is a schema or a model on the library, with \
                 its kind: `schema:@id` or `model:@id`. `library` lists them."
            ))
        })
    }
}

impl JsonSchema for Target {
    fn schema_name() -> Cow<'static, str> {
        "Target".into()
    }

    /// Describes a target as a call writes it: text, with its kind and its id.
    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "pattern": "^(schema|model):@.+$" })
    }
}

/// What a command about one schema or model takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfTarget {
    /// A schema or model on the library, with its kind: `schema:@id` or `model:@id`. `library`
    /// lists them.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. `variants` lists them. Common if not
    /// said.
    #[serde(default)]
    pub variant: Variant,
}

/// What a command about the whole library takes.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfLibrary {
    /// Which version to read: `common`, or a variant's name. `variants` lists them. Common if not
    /// said.
    #[serde(default)]
    pub variant: Variant,
}

impl TryFrom<String> for Target {
    type Error = Error;

    /// Reads a target as a command takes it. As [`Target::from_str`].
    fn try_from(text: String) -> Result<Target, Error> {
        text.parse()
    }
}

/// Every test file under a directory, in name order.
pub(crate) fn test_files(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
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
    /// The target that is every model together, when there are two models or more: it is looked
    /// at and asked of as a model is, and is not written to.
    pub together: Option<String>,
    /// Common's test files, in name order, as the project shows them.
    pub tests: Vec<String>,
    /// One line for each file the library selects that could not be read.
    pub skipped: Vec<String>,
}

/// One schema or model on the library.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct LibraryEntry {
    /// Whether it is a schema or a model.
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
            target: listed.target.to_string(),
            files: listed
                .files
                .iter()
                .map(|file| project.shown(file))
                .collect(),
            kind: listed.target.kind,
            id: listed.target.id,
            schemas: listed.schemas,
        })
        .collect();
    let ids: Vec<LibraryEntry> = ids;
    let models = ids.iter().filter(|entry| entry.kind == Kind::Model);
    let together = (models.count() > 1).then(|| Target::all_models().to_string());
    let mut tests = Vec::new();
    test_files(&project.tests, &mut tests);
    Ok(Library {
        ids,
        together,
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
    /// Whether the target is a schema or a model.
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
    /// The package's name. For the things that have none, `No package`.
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
    /// What the variant being read did to it: added it, or changed what it says or links to.
    /// Nothing, in common and for a thing the variant leaves as common has it.
    pub change: Option<Change>,
}

impl Contents {
    /// Says of each thing what the variant being read did to it: `comparison` is of this target,
    /// from common to that variant.
    pub fn compared(mut self, comparison: &Comparison) -> Contents {
        let things = self
            .packages
            .iter_mut()
            .flat_map(|package| &mut package.things);
        for thing in things {
            thing.change = comparison.change(&thing.id);
        }
        self
    }
}

/// Lists one schema's classes, or one model's elements, grouped by package: packages in name
/// order, the things in each in name order, and what has no package last.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when Gulliver
/// cannot read it.
pub fn contents(kernel: &mut Kernel, target: &Target) -> Result<Contents, Error> {
    let query = match target.kind {
        Kind::Schema => CLASSES,
        Kind::Model => ELEMENTS,
    };
    let table = kernel.select(target, query)?;
    let mut packages: BTreeMap<(bool, String), Vec<Thing>> = BTreeMap::new();
    let mut seen = HashSet::new();
    for row in &table.rows {
        let cell = |at: usize| row.get(at).and_then(|cell| cell.as_deref());
        let Some(thing) = cell(0) else { continue };
        if !seen.insert(thing) {
            continue;
        }
        let (class, package, name) = match target.kind {
            Kind::Schema => ("class", cell(1), None),
            Kind::Model => (cell(1).map(short).unwrap_or_default(), cell(2), cell(3)),
        };
        let key = (package.is_none(), package.unwrap_or(NO_PACKAGE).to_string());
        packages.entry(key).or_default().push(Thing {
            id: thing.to_string(),
            short: short(thing).to_string(),
            name: name.unwrap_or(short(thing)).to_string(),
            class: class.to_string(),
            change: None,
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
        target: target.to_string(),
        kind: target.kind,
        id: target.id.clone(),
        count,
        packages,
    })
}
