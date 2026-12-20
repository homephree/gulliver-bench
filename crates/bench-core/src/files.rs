//! Files read and written by path (DESIGN.md §7): what an agent uses where no command fits, as a
//! person uses an editor. Anything in the project can be read, and anything the library reads.
//! A file can be written only inside the person's own changes: **the limit is here, by path**,
//! and is not an instruction anyone is trusted to follow.

use crate::check::{self, Checked};
use crate::commands::Desk;
use crate::kernel::Kernel;
use crate::project::Project;
use crate::variant::{self, Variant};
use crate::{Error, project};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use ts_rs::TS;

/// The largest file `read-file` answers with, in bytes.
const LARGEST: u64 = 1024 * 1024;

/// What `read-file` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Read {
    /// The file, from the project's folder, as the bench names files: `models/a.model.yaml`,
    /// `variants/evening/0001-evening.model.yaml`, `changes/<you>/draft/texts/why.md`. A file of
    /// the library that lies outside the folder is named by the way there, and one in a fetched
    /// repository by its source and version (`phase@v0.13.0:schemas/core/x.schema.yaml`), as
    /// `library` names it.
    pub file: String,
}

/// What `read-file` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct FileRead {
    /// The file, from the project's folder.
    pub file: String,
    /// What the file holds.
    pub text: String,
}

/// What `write-file` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Write {
    /// The file, from the project's folder. It must be inside a variant of your own changes:
    /// `changes/<you>/<variant>/…`. Anything else is refused.
    pub file: String,
    /// What the file is to hold, whole. A file that is there is written over.
    pub text: String,
}

/// What `write-file` answers: where the file went, and what the variant's check says now.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Written {
    /// The file that was written, from the project's folder.
    pub file: String,
    /// The variant it is part of.
    pub variant: String,
    /// What is wrong in the variant now: with the file just written, and with anything else.
    pub check: Checked,
}

/// Why a path cannot be followed at all: it is not from the project's folder.
fn not_from_the_folder(file: &str) -> Error {
    Error::NotAllowed(format!(
        "`{file}` is not a file named from the project's folder. Name it as the bench does, \
         from the folder the project file is in, with no `..` and no `/` at its start."
    ))
}

/// Returns one part of a path as a plain name, when it is one: not `..`, not the root.
fn plain_name(part: Component<'_>) -> Option<&str> {
    match part {
        Component::Normal(name) => name.to_str(),
        _ => None,
    }
}

/// Returns the names a path is made of, when it is made of plain names alone.
fn plain_names(file: &str) -> Option<Vec<&str>> {
    Path::new(file).components().map(plain_name).collect()
}

/// Returns a file the project or its library holds, as it is on disk, with every link followed.
fn found(project: &Project, file: &str) -> Result<PathBuf, Error> {
    let missing = || {
        Error::NotFound(format!(
            "there is no file `{file}` in the project. `library`, `changes` and `texts` name the \
             files there are."
        ))
    };
    project
        .directory
        .join(file)
        .canonicalize()
        .map_err(|_| missing())
}

/// Whether a file is another person's changes: unshared work that is theirs to show.
fn anothers(project: &Project, person: &str, file: &Path) -> bool {
    let Ok(changes) = project.changes.canonicalize() else {
        return false;
    };
    let mine = changes.join(person);
    file.starts_with(&changes) && !file.starts_with(&mine) && file.parent() != Some(&changes)
}

/// Finds a file of the library by the name the bench gives one in a repository Gulliver fetched
/// (`phase@v0.13.0:schemas/core/x.schema.yaml`), which is no path from the project's folder.
fn fetched(project: &Project, kernel: &Kernel, named: &str) -> Option<PathBuf> {
    let read = kernel.files().into_iter();
    read.filter(|file| project.shown(file) == named)
        .find_map(|file| file.canonicalize().ok())
}

/// Reads one file of the project, or of its library.
///
/// # Errors
///
/// [`Error::NotFound`] when the file is not there; [`Error::NotAllowed`] when it is outside the
/// project and no part of its library, or is another person's changes; [`Error::Invalid`] when
/// it is not text, or is too large to answer with.
pub fn read(desk: &mut Desk, person: &str, ask: &Read) -> Result<FileRead, Error> {
    let (project, kernel) = desk.reading(project::person(person)?, &Variant::Common)?;
    let file = match fetched(project, kernel, &ask.file) {
        Some(file) => file,
        None => found(project, &ask.file)?,
    };
    let inside = file.starts_with(&project.directory);
    let on_the_library = || {
        let files = kernel.files().into_iter();
        files
            .filter_map(|read| read.canonicalize().ok())
            .any(|read| read == file)
    };
    if !inside && !on_the_library() {
        return Err(Error::NotAllowed(format!(
            "`{}` is outside the project, and its library does not read it.",
            ask.file
        )));
    }
    if anothers(project, person, &file) {
        return Err(Error::NotAllowed(format!(
            "`{}` is another person's changes, which are theirs until they share them. \
             `variants` lists what is shared.",
            ask.file
        )));
    }
    let size = file.metadata().map(|about| about.len()).unwrap_or(0);
    if !file.is_file() || size > LARGEST {
        return Err(Error::Invalid(format!(
            "`{}` is not a file of text small enough to answer with ({LARGEST} bytes at most).",
            ask.file
        )));
    }
    let text = std::fs::read_to_string(&file)
        .map_err(|_| Error::Invalid(format!("`{}` is not a file of text.", ask.file)))?;
    Ok(FileRead {
        file: project.shown(&file),
        text,
    })
}

/// Where a file to be written goes: the variant it is part of, and its place on disk.
struct Place {
    variant: String,
    path: PathBuf,
}

/// Whether a folder, as it is on disk with every link followed, is inside another.
fn inside(folder: &Path, of: &Path) -> bool {
    match (folder.canonicalize(), of.canonicalize()) {
        (Ok(folder), Ok(of)) => folder.starts_with(of),
        _ => false,
    }
}

/// Makes the error for a file that is not in a variant of the person's own changes.
fn outside(project: &Project, person: &str, file: &str) -> Error {
    Error::NotAllowed(format!(
        "`{file}` is not inside your own changes. A file is written only in a variant of \
         yours, as `{}/<variant>/…`; common is changed by `adopt`, and a shared variant by \
         `share`.",
        project.shown(&project.changes_of(person))
    ))
}

/// Returns the variant a file is written into, from the name of its folder. Writing to common
/// goes into `draft`, so `draft` need not be there yet; no folder is named for common itself.
fn variant_of(folder: &str) -> Option<Variant> {
    match folder.parse() {
        Ok(Variant::Named(name)) if name == variant::DRAFT => Some(Variant::Common),
        Ok(Variant::Named(name)) => Some(Variant::Named(name)),
        _ => None,
    }
}

impl Place {
    /// Finds where `file` goes, if it is inside a variant of the person's own changes, and makes
    /// the folder it goes in. The path is followed as it is on disk before anything is made, so
    /// a link that leads out of the person's changes gets nothing written where it leads.
    fn of(project: &Project, person: &str, file: &str) -> Result<Place, Error> {
        let outside = || outside(project, person, file);
        let names = plain_names(file).ok_or_else(|| not_from_the_folder(file))?;
        let path = project.directory.join(names.iter().collect::<PathBuf>());
        let within = path.strip_prefix(project.changes_of(person));
        let mut within = within.map_err(|_| outside())?.components();
        let (Some(folder), Some(_)) = (within.next(), within.next()) else {
            return Err(outside());
        };
        let asked = variant_of(&folder.as_os_str().to_string_lossy()).ok_or_else(outside)?;
        let (variant, folders) = variant::written_in(project, person, &asked)?;
        variant::begin_mine(&folders, &variant)?;
        let folder = path.parent().unwrap_or(&folders.mine);
        let stands = folder.ancestors().find(|above| above.exists());
        if !stands.is_some_and(|stands| inside(stands, &folders.mine)) || path.is_symlink() {
            return Err(outside());
        }
        std::fs::create_dir_all(folder).map_err(|why| cannot_write(file, &why))?;
        Ok(Place { variant, path })
    }
}

/// Makes the error for a file the computer would not let be written.
fn cannot_write(file: &str, why: &std::io::Error) -> Error {
    Error::Project(format!("`{file}` could not be written: {why}."))
}

/// Writes one file inside the person's own changes, and says what the variant's check finds.
///
/// # Errors
///
/// [`Error::NotAllowed`] when the file is anywhere but inside a variant of the person's own
/// changes; [`Error::NotFound`] when there is no such variant; [`Error::Project`] when the
/// computer does not let the file be written.
pub fn write(desk: &mut Desk, person: &str, ask: &Write) -> Result<Written, Error> {
    let person = project::person(person)?;
    let place = Place::of(&desk.project, person, &ask.file)?;
    std::fs::write(&place.path, &ask.text).map_err(|why| cannot_write(&ask.file, &why))?;
    let variant = Variant::Named(place.variant.clone());
    let everything = check::Ask {
        variant: variant.clone(),
        target: None,
    };
    let now = desk
        .reading(person, &variant)
        .and_then(|(project, kernel)| check::checked(project, kernel, person, &everything));
    Ok(Written {
        file: desk.project.shown(&place.path),
        variant: place.variant,
        check: Checked::after_a_write(now)?,
    })
}
