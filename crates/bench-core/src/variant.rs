//! Variants (DESIGN.md §4): a named set of changes on top of common. A variant is two folders read
//! after common's library, `variants/<name>/` when it is shared and `changes/<person>/<name>/` for
//! what one person has changed in it. Gulliver reads them as it reads common, so nothing here works
//! out what a variant says.

use crate::Error;
use crate::kernel::Reading;
use crate::project::Project;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use ts_rs::TS;

/// The name common goes by where a variant is named.
pub const COMMON: &str = "common";

/// The name of the variant a person's first change goes into when they have chosen none.
pub const DRAFT: &str = "draft";

/// The file in a variant's folder that says what the variant is for.
pub(crate) const ABOUT_FILE: &str = "variant.yaml";

/// Which version of the library is meant: common, or a variant of it by name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Variant {
    /// What everyone works from, with nothing added.
    #[default]
    Common,
    /// A variant, by the name of its folder.
    Named(String),
}

impl FromStr for Variant {
    type Err = Error;

    /// Reads a variant's name. `common`, or nothing, is common; any other is a folder's name, so
    /// it is letters, digits, `-`, `_` and `.`, and does not begin with a dot.
    fn from_str(name: &str) -> Result<Variant, Error> {
        if name.is_empty() || name == COMMON {
            return Ok(Variant::Common);
        }
        let fits = name.len() <= 60
            && !name.starts_with('.')
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if fits {
            Ok(Variant::Named(name.to_string()))
        } else {
            Err(Error::Invalid(format!(
                "`{name}` cannot be a variant's name: it names a folder, so it is letters, digits, \
                 `-`, `_` and `.`, and does not begin with a dot."
            )))
        }
    }
}

impl TryFrom<String> for Variant {
    type Error = Error;

    fn try_from(name: String) -> Result<Variant, Error> {
        name.parse()
    }
}

impl From<Variant> for String {
    fn from(variant: Variant) -> String {
        variant.to_string()
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Variant::Common => out.write_str(COMMON),
            Variant::Named(name) => out.write_str(name),
        }
    }
}

impl JsonSchema for Variant {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Variant".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "string", "pattern": "^[A-Za-z0-9_-][A-Za-z0-9._-]*$" })
    }
}

/// The two folders a variant is read from. Either may not be there.
#[derive(Debug, Clone)]
pub struct Folders {
    /// `variants/<name>/`: where everyone on the project reads it, once it is shared.
    pub shared: PathBuf,
    /// `changes/<person>/<name>/`: what this person has changed in it.
    pub mine: PathBuf,
}

impl Folders {
    /// Returns the folders of a variant, for one person.
    pub fn of(project: &Project, person: &str, name: &str) -> Folders {
        Folders {
            shared: project.variants.join(name),
            mine: project.changes_of(person).join(name),
        }
    }

    /// Returns whether the variant is anywhere: shared, or begun by this person.
    pub fn exist(&self) -> bool {
        self.shared.is_dir() || self.mine.is_dir()
    }

    /// Returns how Gulliver is to read the variant: common, then the shared folder, then this
    /// person's, each only if it is there.
    pub fn reading(&self) -> Reading {
        let there = |folder: &&PathBuf| folder.is_dir();
        let entry = |folder: &PathBuf| folder.display().to_string();
        Reading {
            instead: Vec::new(),
            after: [&self.shared, &self.mine]
                .into_iter()
                .filter(there)
                .map(entry)
                .collect(),
        }
    }
}

/// What a variant's own file says of it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct About {
    /// What the variant is for, in a line.
    about: String,
}

/// Reads what a variant's folder says the variant is for. A folder with no such file says nothing.
pub(crate) fn about(folder: &Path) -> String {
    std::fs::read_to_string(folder.join(ABOUT_FILE))
        .ok()
        .and_then(|text| serde_saphyr::from_str::<About>(&text).ok())
        .map(|file| file.about)
        .unwrap_or_default()
}

/// Makes a person's folder for a variant, saying what the variant is for.
///
/// # Errors
///
/// [`Error::Project`] when the folder or its file cannot be written.
pub fn begin(folder: &Path, says: &str) -> Result<(), Error> {
    let failed = |problem: &dyn fmt::Display| {
        Error::Project(format!("{} could not be made: {problem}", folder.display()))
    };
    std::fs::create_dir_all(folder).map_err(|problem| failed(&problem))?;
    let file = About {
        about: says.to_string(),
    };
    let text = serde_saphyr::to_string(&file).map_err(|problem| failed(&problem))?;
    std::fs::write(folder.join(ABOUT_FILE), text).map_err(|problem| failed(&problem))
}

/// One row of what `variants` answers: common, or a variant.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct VariantSummary {
    /// Its name: `common`, or the name of the variant's folder.
    pub name: String,
    /// What it is for, in a line.
    pub about: String,
    /// Whether it is shared: everyone on the project reads it.
    pub shared: bool,
    /// Whether the person asking has changes of their own in it.
    pub mine: bool,
    /// How many changes of their own they have in it.
    pub changes: usize,
    /// Whether it has changes, which `changes` lists and `undo` takes back. Common has none: it
    /// is what they are changes to.
    pub lists_changes: bool,
    /// The versions it can be compared with, as `compare` and `view` take them: every other one
    /// the person can read.
    pub compare_with: Vec<String>,
}

/// What `variants` answers: common first, then every variant the person can read.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Variants {
    /// Common, the shared variants, and the person's own.
    pub variants: Vec<VariantSummary>,
    /// The variant a first change goes into when the person is looking at common.
    pub draft: &'static str,
}

/// Returns the names of the folders directly in a folder, in name order. A folder that is not
/// there holds none.
fn folders_in(folder: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| matches!(name.parse(), Ok(Variant::Named(_))))
        .collect();
    names.sort();
    names
}

/// Finds where a person's writing to a version goes: the variant of that name, or, for common,
/// their own variant `draft`. Nothing is written.
///
/// # Errors
///
/// [`Error::NotFound`] when the version is a variant that is not there.
pub(crate) fn written_in(
    project: &Project,
    person: &str,
    asked: &Variant,
) -> Result<(String, Folders), Error> {
    let name = match asked {
        Variant::Common => DRAFT.to_string(),
        Variant::Named(name) => name.clone(),
    };
    let folders = Folders::of(project, person, &name);
    if !folders.exist() && matches!(asked, Variant::Named(_)) {
        return Err(Error::NotFound(format!(
            "there is no variant named `{name}`. `new-variant` makes one."
        )));
    }
    Ok((name, folders))
}

/// Begins a person's own folder of a variant, if it is not there, saying what `draft` is for.
///
/// # Errors
///
/// As [`begin`].
pub(crate) fn begin_mine(folders: &Folders, name: &str) -> Result<(), Error> {
    if folders.mine.is_dir() {
        return Ok(());
    }
    let says = if name == DRAFT {
        "Changes not yet given a name."
    } else {
        ""
    };
    begin(&folders.mine, says)
}

/// Returns the change files in a variant's folder, oldest first: its schema and model files, in
/// the order Gulliver reads them.
pub fn change_files(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && gulliver_kind(path))
        .collect();
    files.sort();
    files
}

/// Returns whether a file's name says it is a schema or a model.
fn gulliver_kind(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    name.is_some_and(|name| name.contains(".model.") || name.contains(".schema."))
}

/// Describes common as `variants` lists it.
fn common() -> VariantSummary {
    VariantSummary {
        name: COMMON.to_string(),
        about: "What everyone on the project works from.".to_string(),
        shared: true,
        mine: false,
        changes: 0,
        lists_changes: false,
        compare_with: Vec::new(),
    }
}

/// Describes one variant as `variants` lists it, but for what it can be compared with.
fn summary(project: &Project, person: &str, name: &str) -> VariantSummary {
    let folders = Folders::of(project, person, name);
    let said = about(&folders.shared);
    VariantSummary {
        name: name.to_string(),
        about: if said.is_empty() {
            about(&folders.mine)
        } else {
            said
        },
        shared: folders.shared.is_dir(),
        mine: folders.mine.is_dir(),
        changes: change_files(&folders.mine).len(),
        lists_changes: true,
        compare_with: Vec::new(),
    }
}

/// Lists common and every variant a person can read: the shared ones, and their own.
pub fn list(project: &Project, person: &str) -> Variants {
    let (shared, mine) = (
        folders_in(&project.variants),
        folders_in(&project.changes_of(person)),
    );
    let mut names: Vec<&String> = shared.iter().chain(&mine).collect();
    names.sort();
    names.dedup();
    let named = names.into_iter().map(|name| summary(project, person, name));
    let mut variants: Vec<VariantSummary> = std::iter::once(common()).chain(named).collect();
    // Any version can be compared with any other.
    let all: Vec<String> = variants
        .iter()
        .map(|variant| variant.name.clone())
        .collect();
    for variant in &mut variants {
        let others = all.iter().filter(|name| **name != variant.name);
        variant.compare_with = others.cloned().collect();
    }
    Variants {
        variants,
        draft: DRAFT,
    }
}

/// What `new-variant` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct New {
    /// The variant's name. It names a folder: letters, digits, `-`, `_` and `.`.
    pub name: Variant,
    /// What the variant is for, in a line.
    #[serde(default)]
    pub about: String,
}

/// Makes a new variant of the person's own: `changes/<person>/<name>/`, with what it is for.
///
/// # Errors
///
/// [`Error::Invalid`] when the name is common's or a variant already has it, and
/// [`Error::Project`] when the folder cannot be made.
pub fn new(project: &Project, person: &str, ask: &New) -> Result<VariantSummary, Error> {
    let Variant::Named(name) = &ask.name else {
        return Err(Error::Invalid(format!(
            "`{COMMON}` is what everyone works from, and cannot be a variant's name."
        )));
    };
    let folders = Folders::of(project, person, name);
    if folders.exist() {
        return Err(Error::Invalid(format!(
            "there is already a variant named `{name}`. `variants` lists them."
        )));
    }
    begin(&folders.mine, &ask.about)?;
    let mut listed = list(project, person).variants.into_iter();
    let made = listed.find(|variant| &variant.name == name);
    made.ok_or_else(|| Error::Internal(format!("the new variant `{name}` is not listed")))
}
