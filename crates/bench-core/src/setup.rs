//! Making a project (DESIGN.md §3): looking at a folder to see what could be its library, and
//! writing the two small files that make it a project. This is the one time the bench writes
//! outside a person's changes and the shared variants, and it writes only files that are not there
//! yet: `bench.yaml`, and `gulliver.yaml` when the folder has none.

use crate::commands::Desk;
use crate::library::Kind;
use crate::project::{LIBRARY_FILE, PROJECT_FILE, ProjectSummary};
use crate::{Error, kernel};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use ts_rs::TS;
use walkdir::{DirEntry, WalkDir};

/// How many folders down a survey looks.
const DEPTH: usize = 6;
/// The folders a survey does not look in, wherever they are: what a build or a tool keeps.
const PASSED_OVER: &[&str] = &["target", "node_modules"];
/// The folders at the top of a project that hold changes to its library, not its library.
const OF_VARIANTS: &[&str] = &["changes", "variants"];

/// What `survey` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// The folder to look in, in full.
    pub folder: String,
}

/// What `survey` answers: what a folder holds that a project could be made of.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Survey {
    /// The folder, in full.
    pub folder: String,
    /// Whether the folder is there. `new-project` makes one that is not.
    pub there: bool,
    /// The project file, when the folder is a project already. `open` opens it.
    pub project: Option<String>,
    /// Gulliver's library file, when the folder has one. A new project uses it as it stands.
    pub library: Option<String>,
    /// The library entries that would select the schemas and models found: one for each folder
    /// that holds any, as `new-project` takes them.
    pub entries: Vec<Entry>,
    /// The schemas and models those entries select together.
    pub ids: Vec<Declared>,
    /// The schemas the models found are written against that none of the files found is: the
    /// library needs an entry for wherever each is kept.
    pub wanted: Vec<String>,
    /// One line for each file found that Gulliver could not read.
    pub skipped: Vec<String>,
}

/// One library entry a survey proposes.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Entry {
    /// The entry, as the library file writes it: a glob, from the folder.
    pub entry: String,
    /// Whether it selects schemas or models.
    pub kind: Kind,
    /// How many files it selects.
    pub files: usize,
}

/// One schema or model a survey found.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Declared {
    /// Whether it is a schema or a model.
    pub kind: Kind,
    /// Its id.
    pub id: String,
    /// How many files make it up.
    pub files: usize,
    /// The ids of the schemas a model is written against.
    pub schemas: Vec<String>,
}

/// Reads a schema's or a model's kind from its file's name, with the ending it is written in.
fn kind_of(name: &str) -> Option<(Kind, &str)> {
    let (rest, ending) = name.rsplit_once('.')?;
    let kind = match rest.rsplit_once('.')?.1 {
        "schema" => Kind::Schema,
        "model" => Kind::Model,
        _ => return None,
    };
    matches!(ending, "yaml" | "yml" | "json").then_some((kind, ending))
}

/// Whether a survey passes over a folder: a hidden one, a tool's, or a project's own changes.
fn passed_over(entry: &DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    let of_variants = entry.depth() == 1 && OF_VARIANTS.contains(&name.as_ref());
    entry.file_type().is_dir()
        && entry.depth() > 0
        && (name.starts_with('.') || PASSED_OVER.contains(&name.as_ref()) || of_variants)
}

/// Finds the folders under `folder` that hold schemas or models, and gives an entry for each.
fn entries(folder: &Path) -> Vec<Entry> {
    let mut found: BTreeMap<String, Entry> = BTreeMap::new();
    let walk = WalkDir::new(folder).max_depth(DEPTH).sort_by_file_name();
    for file in walk.into_iter().filter_entry(|e| !passed_over(e)).flatten() {
        let name = file.file_name().to_string_lossy();
        let Some((kind, ending)) = kind_of(&name).filter(|_| file.file_type().is_file()) else {
            continue;
        };
        let above = file.path().parent();
        let inside = above.and_then(|at| at.strip_prefix(folder).ok());
        let parts = inside.into_iter().flat_map(Path::components);
        let mut entry: Vec<String> = parts
            .map(|part| part.as_os_str().to_string_lossy().to_string())
            .collect();
        entry.push(format!("*.{kind}.{ending}"));
        let entry = entry.join("/");
        let files = &mut found
            .entry(entry.clone())
            .or_insert(Entry {
                entry,
                kind,
                files: 0,
            })
            .files;
        *files += 1;
    }
    // Schemas are read before the models written against them.
    let mut entries: Vec<Entry> = found.into_values().collect();
    entries.sort_by_key(|entry| entry.kind != Kind::Schema);
    entries
}

/// Looks at a folder: whether it is a project already, and what schemas and models it holds.
///
/// # Errors
///
/// [`Error::Invalid`] when `folder` is not written in full.
pub fn survey(ask: &Look) -> Result<Survey, Error> {
    let folder = whole(&ask.folder)?;
    let there_as = |name: &str| {
        let file = folder.join(name);
        file.is_file().then(|| file.display().to_string())
    };
    let entries = entries(&folder);
    let asked: Vec<String> = entries.iter().map(|entry| entry.entry.clone()).collect();
    let (listing, mut skipped) = match kernel::selected(&folder, &asked) {
        Ok(listing) => (listing, Vec::new()),
        Err(problem) => (kernel::Listing::default(), vec![problem.to_string()]),
    };
    skipped.extend(listing.skipped);
    let ids: Vec<Declared> = listing.entries.into_iter().map(declared).collect();
    let is_found = |id: &String| ids.iter().any(|d| d.kind == Kind::Schema && &d.id == id);
    let mut wanted: Vec<String> = Vec::new();
    for schema in ids.iter().flat_map(|declared| &declared.schemas) {
        if !is_found(schema) && !wanted.contains(schema) {
            wanted.push(schema.clone());
        }
    }
    Ok(Survey {
        there: folder.is_dir(),
        project: there_as(PROJECT_FILE),
        library: there_as(LIBRARY_FILE),
        folder: folder.display().to_string(),
        entries,
        ids,
        wanted,
        skipped,
    })
}

/// Describes one schema or model Gulliver listed.
fn declared(listed: kernel::Listed) -> Declared {
    Declared {
        kind: listed.target.kind,
        id: listed.target.id,
        files: listed.files.len(),
        schemas: listed.schemas,
    }
}

/// A folder's path in full, as the system the bench runs on writes one.
const A_WHOLE_PATH: &str = if cfg!(windows) {
    r"C:\Users\…\my-project"
} else if cfg!(target_os = "macos") {
    "/Users/…/my-project"
} else {
    "/home/…/my-project"
};

/// Reads a folder's path, which must be written in full: the bench may be running anywhere.
fn whole(folder: &str) -> Result<PathBuf, Error> {
    let path = PathBuf::from(folder.trim());
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(Error::Invalid(format!(
            "`{folder}` is not a folder's path in full. Give it from the top: `{A_WHOLE_PATH}`."
        )))
    }
}

/// What `new-project` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct New {
    /// The folder the project is to be, in full. One that is not there is made, where the folder
    /// above it is.
    pub folder: String,
    /// What the project is called. The folder's name if not said.
    pub title: Option<String>,
    /// What the project is about, in a sentence or two.
    pub about: Option<String>,
    /// The library: where the schemas and models that make up common are, in the order they are
    /// read. Each entry is a file, a folder or a glob, from the project's folder or in full.
    /// `survey` proposes them. Left out where the folder has a `gulliver.yaml`, which is then used
    /// as it stands.
    #[serde(default)]
    pub library: Vec<String>,
}

/// What `new-project` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Made {
    /// The files and folders that were written, in full. Nothing that was there was changed.
    pub wrote: Vec<String>,
    /// The new project, which is now the open one.
    pub project: ProjectSummary,
}

/// `bench.yaml`, as a new project's is written.
#[derive(Serialize)]
struct ProjectFile<'a> {
    title: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    about: &'a str,
    library: &'static str,
}

/// `gulliver.yaml`, as a new project's is written.
#[derive(Serialize)]
struct LibraryFile<'a> {
    library: &'a [String],
}

/// What making a project has written so far, so that a project that cannot be opened leaves
/// nothing behind.
#[derive(Default)]
struct Written(Vec<PathBuf>);

impl Written {
    /// Makes a folder that is not there.
    fn folder(&mut self, folder: &Path) -> Result<(), Error> {
        std::fs::create_dir(folder).map_err(|problem| not_written(folder, &problem))?;
        self.0.push(folder.to_path_buf());
        Ok(())
    }

    /// Writes a file that is not there, as YAML under a line saying what it is.
    fn file<T: Serialize>(&mut self, file: &Path, says: &str, holds: &T) -> Result<(), Error> {
        let yaml = serde_saphyr::to_string(holds).map_err(|problem| {
            Error::Internal(format!("{says} could not be written: {problem}"))
        })?;
        std::fs::write(file, format!("# {says}\n{yaml}"))
            .map_err(|problem| not_written(file, &problem))?;
        self.0.push(file.to_path_buf());
        Ok(())
    }

    /// Takes away everything that was written, last first. A folder is taken away only if empty.
    fn taken_back(self) {
        for path in self.0.into_iter().rev() {
            let _ = if path.is_dir() {
                std::fs::remove_dir(&path)
            } else {
                std::fs::remove_file(&path)
            };
        }
    }

    /// Returns what was written, as paths in full.
    fn listed(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|path| path.display().to_string())
            .collect()
    }
}

/// Makes the error for a file or folder that could not be written.
fn not_written(path: &Path, problem: &std::io::Error) -> Error {
    Error::Project(format!(
        "{} could not be written: {problem}",
        path.display()
    ))
}

/// Makes a folder into a project and opens it: writes `bench.yaml`, and `gulliver.yaml` where
/// there is none. If the project cannot then be opened, what was written is taken away again.
///
/// # Errors
///
/// [`Error::Invalid`] when the folder is a project already, when it has a library file and the
/// call gives a library too, or when the project that was written cannot be opened, which says
/// why; [`Error::Project`] when a file cannot be written.
pub fn new_project(person: &str, ask: &New) -> Result<(Desk, Made), Error> {
    let folder = whole(&ask.folder)?;
    let (project_file, library_file) = (folder.join(PROJECT_FILE), folder.join(LIBRARY_FILE));
    if project_file.exists() {
        return Err(Error::Invalid(format!(
            "{} is a project already. `open` opens it.",
            folder.display()
        )));
    }
    if library_file.exists() && !ask.library.is_empty() {
        return Err(Error::Invalid(format!(
            "{} is there already, and says what the library is. Leave `library` out to use it as \
             it stands.",
            library_file.display()
        )));
    }
    let named = folder
        .file_name()
        .map(|name| name.to_string_lossy().to_string());
    let title = ask
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty());
    let title = title.map(str::to_string).or(named).unwrap_or_default();
    let mut written = Written::default();
    let made = write(&mut written, &folder, &title, ask).and_then(|()| Desk::open(&project_file));
    match made {
        Ok(desk) => {
            let project = desk.project.summary(person);
            let wrote = written.listed();
            Ok((desk, Made { wrote, project }))
        }
        Err(problem) => {
            written.taken_back();
            Err(Error::Invalid(format!(
                "the project was not made, and nothing was left behind: {problem}"
            )))
        }
    }
}

/// Writes a new project's files.
fn write(written: &mut Written, folder: &Path, title: &str, ask: &New) -> Result<(), Error> {
    if !folder.exists() {
        written.folder(folder)?;
    }
    let library_file = folder.join(LIBRARY_FILE);
    if !library_file.exists() {
        let says = format!(
            "The library of {title}: what common is. Each entry is a file, a folder or a glob, \
             read in this order."
        );
        let library = LibraryFile {
            library: &ask.library,
        };
        written.file(&library_file, &says, &library)?;
    }
    let says =
        format!("The project file of {title}, for Gulliver Bench. Paths are from this file.");
    let project = ProjectFile {
        title,
        about: ask.about.as_deref().map(str::trim).unwrap_or_default(),
        library: LIBRARY_FILE,
    };
    written.file(&folder.join(PROJECT_FILE), &says, &project)
}
