//! The project file (DESIGN.md §3): `bench.yaml`. It is small and says where things are; everything
//! a project holds is in the directory it lies in. Reading it writes nothing.

use crate::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// The project file's name, when a directory is given in its place.
pub const PROJECT_FILE: &str = "bench.yaml";
/// What Gulliver calls its library file. The bench reads the library through Gulliver, which finds
/// it by this name.
pub const LIBRARY_FILE: &str = "gulliver.yaml";

fn library() -> String {
    LIBRARY_FILE.into()
}
fn variants() -> String {
    "variants".into()
}
fn changes() -> String {
    "changes".into()
}
fn texts() -> String {
    "texts".into()
}
fn views() -> String {
    "views".into()
}

fn tests() -> String {
    "tests".into()
}

/// `bench.yaml`, as written. Paths are relative to the file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default)]
    title: String,
    #[serde(default)]
    about: String,
    #[serde(default = "library")]
    library: String,
    #[serde(default = "variants")]
    variants: String,
    #[serde(default = "changes")]
    changes: String,
    #[serde(default = "tests")]
    tests: String,
    #[serde(default = "texts")]
    texts: String,
    #[serde(default = "views")]
    views: String,
    #[serde(default)]
    legend: Option<String>,
}

/// An open project: what its file says, with every path made whole.
#[derive(Debug, Clone)]
pub struct Project {
    /// What the project is called.
    pub title: String,
    /// What the project is about, in a sentence or two.
    pub about: String,
    /// The directory the project file lies in. Every path shown to a person is relative to it.
    pub directory: PathBuf,
    /// The project file itself.
    pub file: PathBuf,
    /// Gulliver's library file: what common is.
    pub library: PathBuf,
    /// Shared variants, one folder each.
    pub variants: PathBuf,
    /// Each person's own changes, in a folder under their name.
    pub changes: PathBuf,
    /// Common's regression tests.
    pub tests: PathBuf,
    /// Common's texts: Markdown that points at the model.
    pub texts: PathBuf,
    /// Common's saved views: each a view of a chosen part of a schema or model.
    pub views: PathBuf,
    /// The legend the project's map goes by, when the project has one.
    pub legend: Option<PathBuf>,
}

/// What `project` answers: the open project, as a person reads it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ProjectSummary {
    /// The project's title: what its file says, or the name of its folder.
    pub title: String,
    /// What the project is about, as its file says. Empty when the file does not say.
    pub about: String,
    /// The folder the project file lies in, in full.
    pub directory: String,
    /// The project file, in full: what `open` takes to open this project again.
    pub file: String,
    /// Who is asking: the person whose changes these are.
    pub person: String,
    /// The variant being looked at. Until there are variants, always `common`.
    pub variant: &'static str,
    /// Where the project keeps its files.
    pub places: Vec<Place>,
}

/// One place a project keeps something.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Place {
    /// The file or folder, from the project's folder. A folder ends in `/`.
    pub path: String,
    /// What it holds, as a sentence.
    pub holds: &'static str,
    /// Whether it is there yet. A person's own folder is made when they first change something.
    pub there: bool,
}

impl Project {
    /// Reads a project file, or the one in a directory.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no file at `path`, and [`Error::Project`] when the file
    /// cannot be read, says something a project file may not, or names a library that is not
    /// there.
    pub fn read(path: &Path) -> Result<Project, Error> {
        let file = if path.is_dir() {
            path.join(PROJECT_FILE)
        } else {
            path.to_path_buf()
        };
        let file = file.canonicalize().map_err(|e| {
            Error::NotFound(format!(
                "cannot open the project file {}: {e}",
                file.display()
            ))
        })?;
        let text = std::fs::read_to_string(&file).map_err(|e| {
            Error::Project(format!(
                "cannot read the project file {}: {e}",
                file.display()
            ))
        })?;
        let written: Written = serde_saphyr::from_str(&text).map_err(|e| {
            Error::Project(format!(
                "{}: {e}\n\nA project file may say: title, about, library, variants, changes, \
                 tests, texts, views, legend.",
                file.display()
            ))
        })?;
        let directory = file.parent().unwrap_or(Path::new("/")).to_path_buf();
        let library = directory.join(&written.library);
        if library.file_name().and_then(|name| name.to_str()) != Some(LIBRARY_FILE) {
            return Err(Error::Project(format!(
                "{}: `library: {}` must name a file called {LIBRARY_FILE}, which is how Gulliver \
                 finds a library.",
                file.display(),
                written.library
            )));
        }
        if !library.is_file() {
            return Err(Error::Project(format!(
                "{}: the library file {} is not there.",
                file.display(),
                library.display()
            )));
        }
        let title = if written.title.trim().is_empty() {
            directory
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default()
        } else {
            written.title.trim().to_string()
        };
        Ok(Project {
            title,
            about: written.about.trim().to_string(),
            variants: directory.join(&written.variants),
            changes: directory.join(&written.changes),
            tests: directory.join(&written.tests),
            texts: directory.join(&written.texts),
            views: directory.join(&written.views),
            legend: written.legend.map(|legend| directory.join(legend)),
            library,
            file,
            directory,
        })
    }

    /// A path as a person reads it: from the project's directory, with `/` between its parts. A
    /// file outside the project (a schema in a checkout beside it) is named by the way there, with
    /// `..` for each folder up. A file in a repository Gulliver fetched is named as Gulliver names
    /// it, by its source and version (`phase@v0.13.0:schemas/core/x.schema.yaml`), which reads the
    /// same on every machine; where its copy is kept does not.
    pub fn shown(&self, path: &Path) -> String {
        let as_read = path.display().to_string();
        let in_a_source = gulliver::model::sources::shown(&as_read);
        if in_a_source != as_read {
            return in_a_source.replace('\\', "/");
        }
        let whole = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let (from, to): (Vec<_>, Vec<_>) = (
            self.directory.components().collect(),
            whole.components().collect(),
        );
        let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
        if shared == 0 {
            return whole.display().to_string();
        }
        let ups = std::iter::repeat_n("..".to_string(), from.len() - shared);
        ups.chain(
            to[shared..]
                .iter()
                .map(|part| part.as_os_str().to_string_lossy().to_string()),
        )
        .collect::<Vec<_>>()
        .join("/")
    }

    /// A person's own folder: where their changes are kept. It is made when they first change
    /// something, not before.
    pub fn changes_of(&self, person: &str) -> PathBuf {
        self.changes.join(person)
    }

    /// Describes the project to one person: what it is, and where each of its files is kept.
    pub fn summary(&self, person: &str) -> ProjectSummary {
        let mut places = vec![
            self.place(
                &self.file,
                "The project file: the title, and where the rest is.",
            ),
            self.place(
                &self.library,
                "Gulliver's library file: the schemas and models that make up common.",
            ),
            self.place(
                &self.tests,
                "Common's regression tests: what the agreed model must say.",
            ),
            self.place(
                &self.texts,
                "Common's texts: Markdown that points at the model.",
            ),
            self.place(
                &self.views,
                "Common's saved views: each a view of a chosen part of a schema or model.",
            ),
            self.place(&self.variants, "Shared variants, one folder each."),
            self.place(
                &self.changes_of(person),
                "Your own changes, one folder for each variant you are working on. Made when you \
                 first change something.",
            ),
        ];
        if let Some(legend) = &self.legend {
            let holds = "The legend: the bands of the map, which class sits in which.";
            places.insert(2, self.place(legend, holds));
        }
        ProjectSummary {
            title: self.title.clone(),
            about: self.about.clone(),
            directory: self.directory.display().to_string(),
            file: self.file.display().to_string(),
            person: person.to_string(),
            variant: "common",
            places,
        }
    }

    /// Describes one place the project keeps something.
    fn place(&self, path: &Path, holds: &'static str) -> Place {
        let folder = if path.is_dir() { "/" } else { "" };
        Place {
            path: self.shown(path) + folder,
            holds,
            there: path.exists(),
        }
    }
}

/// What `reveal` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reveal {
    /// The file, as the project shows it: from the project's folder. `thing` gives the file that
    /// says each property, and `changes` the file of each change.
    pub file: String,
}

/// What `reveal` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Revealed {
    /// The file that was shown, in full.
    pub file: String,
}

/// Shows a file of the project in the computer's own file manager, on the machine the bench runs
/// on.
///
/// # Errors
///
/// [`Error::NotFound`] when there is no such file, and [`Error::Internal`] when the file manager
/// could not be asked.
pub fn reveal(project: &Project, ask: &Reveal) -> Result<Revealed, Error> {
    let file = project.directory.join(&ask.file);
    let file = file.canonicalize().map_err(|problem| {
        Error::NotFound(format!(
            "there is no file `{}` to show: {problem}",
            ask.file
        ))
    })?;
    opener::reveal(&file).map_err(|problem| {
        Error::Internal(format!("{} could not be shown: {problem}", file.display()))
    })?;
    Ok(Revealed {
        file: file.display().to_string(),
    })
}

/// A person's name is a folder's name, so it is kept to what every file system takes.
///
/// # Errors
///
/// [`Error::Invalid`] when the name could not be a folder's.
pub fn person(name: &str) -> Result<&str, Error> {
    let fits = !name.is_empty()
        && name.len() <= 60
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !name.starts_with('.');
    if fits {
        Ok(name)
    } else {
        Err(Error::Invalid(format!(
            "`{name}` cannot be a person's name here: it names their folder, so it is letters, \
             digits, `-`, `_` and `.`, and does not begin with a dot."
        )))
    }
}
