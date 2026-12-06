//! The project file (DESIGN.md §3): `bench.yaml`. It is small and says where things are; everything
//! a project holds is in the directory it lies in. Reading it writes nothing.

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The project file's name, when a directory is given in its place.
pub const PROJECT_FILE: &str = "bench.yaml";
/// What Gulliver calls its library file. The bench reads the library through Gulliver, which finds
/// it by this name.
const LIBRARY_FILE: &str = "gulliver.yaml";

fn library() -> String {
    LIBRARY_FILE.into()
}
fn variants() -> String {
    "variants".into()
}
fn changes() -> String {
    "changes".into()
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
    #[serde(default)]
    legend: Option<String>,
}

/// An open project: what its file says, with every path made whole.
#[derive(Debug, Clone)]
pub struct Project {
    pub title: String,
    pub about: String,
    /// The directory the project file lies in. Every path shown to a person is relative to it.
    pub directory: PathBuf,
    pub file: PathBuf,
    /// Gulliver's library file: what common is.
    pub library: PathBuf,
    /// Shared variants, one folder each.
    pub variants: PathBuf,
    /// Each person's own changes, in a folder under their name.
    pub changes: PathBuf,
    /// Common's regression tests.
    pub tests: PathBuf,
    pub legend: Option<PathBuf>,
}

impl Project {
    /// Reads a project file, or the one in a directory.
    pub fn read(path: &Path) -> Result<Project, String> {
        let file = if path.is_dir() {
            path.join(PROJECT_FILE)
        } else {
            path.to_path_buf()
        };
        let file = file
            .canonicalize()
            .map_err(|e| format!("cannot open the project file {}: {e}", file.display()))?;
        let text = std::fs::read_to_string(&file)
            .map_err(|e| format!("cannot read the project file {}: {e}", file.display()))?;
        let written: Written = serde_saphyr::from_str(&text).map_err(|e| {
            format!(
                "{}: {e}\n\nA project file may say: title, about, library, variants, changes, \
                 tests, legend.",
                file.display()
            )
        })?;
        let directory = file.parent().unwrap_or(Path::new("/")).to_path_buf();
        let library = directory.join(&written.library);
        if library.file_name().and_then(|name| name.to_str()) != Some(LIBRARY_FILE) {
            return Err(format!(
                "{}: `library: {}` must name a file called {LIBRARY_FILE}, which is how Gulliver \
                 finds a library.",
                file.display(),
                written.library
            ));
        }
        if !library.is_file() {
            return Err(format!(
                "{}: the library file {} is not there.",
                file.display(),
                library.display()
            ));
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
            legend: written.legend.map(|legend| directory.join(legend)),
            library,
            file,
            directory,
        })
    }

    /// A path as a person reads it: from the project's directory, with `/` between its parts. A
    /// file outside the project (a schema in a checkout beside it) is named by the way there, with
    /// `..` for each folder up.
    pub fn shown(&self, path: &Path) -> String {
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
}

/// A person's name is a folder's name, so it is kept to what every file system takes.
pub fn person(name: &str) -> Result<&str, String> {
    let fits = !name.is_empty()
        && name.len() <= 60
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !name.starts_with('.');
    if fits {
        Ok(name)
    } else {
        Err(format!(
            "`{name}` cannot be a person's name here: it names their folder, so it is letters, \
             digits, `-`, `_` and `.`, and does not begin with a dot."
        ))
    }
}
