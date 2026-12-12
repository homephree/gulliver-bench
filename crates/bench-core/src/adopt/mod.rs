//! Adopting (DESIGN.md §4.8). **Adopt** folds a shared variant into common. It is how common
//! moves on, and the only time the bench writes common's own files.
//!
//! - **Common's tests decide.** They are run on the variant first ([`crate::tested`]), with any
//!   test file the variant changes in place of common's. A test that does not hold stops the
//!   adoption, and each test says whether the variant changed it.
//! - **It is compacted first**, in memory: what is folded in is one part for each schema or
//!   model and package ([`crate::compact`]). Each is carried out on common's own file for it, or
//!   becomes a file.
//! - **It is proved.** Common's files as they would be are written into a folder nothing reads,
//!   Gulliver reads the library from them, and every statement is compared with the variant's
//!   ([`crate::proof`]). If anything differs, nothing is written.
//! - **Ids that clash stop it.** An id the variant gives a new element, which another variant
//!   gives one too, is listed ([`Clash`]), and nothing is written unless the call says to adopt
//!   all the same.
//! - Then common's files are written, the proof is made once more on the library as it now is,
//!   and the variant's folder leaves `variants/`. If that last proof fails (a new file the
//!   library does not read), every file is put back as it was.
//!
//! Anyone's unshared changes to the variant stay in their own folder: a variant of their own, on
//! the new common.

mod clash;
mod model;
mod schema;

pub use clash::{Clash, IfClash};

use crate::Error;
use crate::change;
use crate::commands::library_directory;
use crate::compact::{self, Part, Piece};
use crate::kernel::{Kernel, Reading};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::proof::{Difference, Graphs};
use crate::saved::{self, VIEWS_FOLDER};
use crate::tested::{self, TESTS_FOLDER, Tested};
use crate::texts::{self, TEXTS_FOLDER};
use crate::variant::{self, ABOUT_FILE, Folders, Variant};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// Whether `adopt` is to write, or only to say what it would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Write {
    /// Write nothing: run the tests, work out common's files and prove them, and say what
    /// adopting would do.
    #[default]
    No,
    /// Adopt: write common's files and take the variant away.
    Yes,
}

/// What `adopt` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The shared variant to fold into common, by name. `variants` lists them.
    pub variant: Variant,
    /// `yes` to adopt. Left out, or `no`, nothing is written, and the answer says what adopting
    /// would do.
    #[serde(default)]
    pub write: Write,
    /// What to do when the variant gives a new element an id that another variant gives one
    /// too: `stop` (write nothing and list them) or `adopt`. `stop` if not said.
    #[serde(default)]
    pub clash: IfClash,
}

/// What came of an adoption, or would.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export_to = "answers.ts", rename_all = "kebab-case")]
pub enum Outcome {
    /// Common now says what the variant said, and the variant is gone from `variants/`.
    Adopted,
    /// Nothing was written, because that was not asked. Every test holds and the proof is
    /// made: `write: yes` would adopt.
    Ready,
    /// Nothing was written: one of common's tests does not hold in the variant.
    TestsUnmet,
    /// Nothing was written: common's files as they would be do not say what the variant says.
    NotTheSame,
    /// Nothing was written: the variant gives a new element an id that another variant gives
    /// one too. Every test holds and the proof is made: `clash: adopt` would adopt all the same.
    IdsClash,
    /// Nothing was kept: common's library does not read a file adopting adds. The files were
    /// put back as they were.
    NotRead,
}

/// What adopting does to one of common's files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum How {
    /// Common has the file, and what the variant says is carried out on it.
    Merged,
    /// Common has no such file, and gains it.
    New,
    /// A test file, a text or a saved view of common's, which the variant's takes the place of.
    Replaced,
}

/// One of common's files that adopting writes.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct AdoptedFile {
    /// The file, as the project shows it.
    pub file: String,
    /// What is done to it.
    pub how: How,
}

/// What `adopt` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Adopted {
    /// The variant.
    pub variant: String,
    /// What came of it.
    pub outcome: Outcome,
    /// Each of common's tests as it stands in the variant: what became of it when it was run,
    /// and whether the variant added, changed or removed it.
    pub tests: Vec<Tested>,
    /// Common's files that are written, or would be.
    pub files: Vec<AdoptedFile>,
    /// Every statement the variant makes that common's files would not, and the other way
    /// about. Nothing, when the proof is made.
    pub differs: Vec<Difference>,
    /// The new files common's library does not read. Give the library file an entry that
    /// selects them, and adopt again.
    pub unread: Vec<String>,
    /// The ids the variant gives new elements that another variant you can read gives a new
    /// element too. Adopted, the other variant's element and this one are one element.
    pub clashes: Vec<Clash>,
}

/// Returns whether a file lies in the project's folder, and so is one the bench may write.
fn lies_in(file: &Path, project: &Path) -> bool {
    let whole = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    whole.starts_with(project)
}

/// Returns a path in a folder for a new file of this name: the name itself, or with a number
/// before its ending where a file of that name is there or is about to be.
fn free_of(folder: &Path, name: &str, taken: &[&Path]) -> PathBuf {
    let is_free = |path: &Path| !path.exists() && !taken.contains(&path);
    let (stem, ending) = name.split_once('.').unwrap_or((name, ""));
    let numbered = (2..).map(|number| folder.join(format!("{stem}-{number}.{ending}")));
    let mut candidates = std::iter::once(folder.join(name)).chain(numbered);
    let free = candidates.find(|path| is_free(path));
    free.expect("there is always a number not yet used")
}

/// As [`free_of`], with no file about to be written.
fn free(folder: &Path, name: &str) -> PathBuf {
    free_of(folder, name, &[])
}

/// Says that a file could not be written, moved or taken away.
fn failed(path: &Path, problem: std::io::Error) -> Error {
    Error::Project(format!(
        "{} could not be written: {problem}",
        path.display()
    ))
}

/// What a file of common's is part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartOf {
    /// The library: a file of a schema or a model, which Gulliver reads.
    Library,
    /// Common's tests, which Gulliver reads only to run them.
    Tests,
    /// Common's texts and saved views, which Gulliver does not read.
    Texts,
}

/// One of common's files as adopting would leave it.
struct Planned {
    /// Where it is, or is to be.
    path: PathBuf,
    /// What it is to say.
    text: String,
    /// What that does to common.
    how: How,
    /// What the file is part of.
    part_of: PartOf,
}

/// Returns the comments a file begins with, which are kept when the file is written again.
fn leading_comments(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let comments = text.lines().take_while(|line| line.starts_with('#'));
    comments.map(|line| format!("{line}\n")).collect()
}

/// An adoption being worked out: the variant, and how the library is read with it.
struct Adoption<'a> {
    project: &'a Project,
    /// The folder Gulliver is opened in.
    directory: PathBuf,
    /// The variant's name.
    name: String,
    /// The variant's folder in `variants/`.
    shared: PathBuf,
}

impl Adoption<'_> {
    /// Returns how Gulliver reads the variant as everyone does: common, then its folder.
    fn reading(&self) -> Reading {
        Reading {
            instead: Vec::new(),
            after: vec![self.shared.display().to_string()],
        }
    }

    /// Returns the folder a new file of a schema or model goes into: beside common's files of
    /// it that lie in the project, or beside any file of that kind there, or the project's
    /// `models/` or `schemas/`.
    fn folder_for(&self, target: &Target, own: &[PathBuf], library: &[PathBuf]) -> PathBuf {
        let ending = format!(".{}.yaml", target.kind);
        let of_kind = |file: &&PathBuf| file.to_string_lossy().ends_with(&ending);
        let within = |file: &&PathBuf| lies_in(file, &self.project.directory);
        let beside = own
            .iter()
            .chain(library.iter().filter(of_kind))
            .find(within);
        let folder = beside.and_then(|file| file.parent().map(Path::to_path_buf));
        folder.unwrap_or_else(|| self.project.directory.join(format!("{}s", target.kind)))
    }

    /// Works out common's files of one model as the variant's parts leave them.
    fn model(
        &self,
        common: &mut Kernel,
        whole: &mut Kernel,
        target: &Target,
        parts: &[Piece],
    ) -> Result<Vec<Planned>, Error> {
        let files = common.parts(target).unwrap_or_default();
        let own = model::own(&files, &self.project.directory)?;
        let paths: Vec<PathBuf> = own.iter().map(|own| own.path.clone()).collect();
        let package = compact::element_packages(whole, target);
        let mut merging = model::Common {
            target,
            own,
            package: &package,
            folder: self.folder_for(target, &paths, &common.files()),
        };
        for piece in parts {
            if let Part::Model(part) = &piece.part {
                merging.adopt(part)?;
            }
        }
        let changed = merging
            .own
            .into_iter()
            .filter(|own| own.state != model::State::Untouched);
        let planned = |own: model::Own| {
            let how = match own.state {
                model::State::New => How::New,
                _ => How::Merged,
            };
            Ok(Planned {
                text: format!(
                    "{}{}",
                    leading_comments(&own.path),
                    change::yaml(&own.part)?
                ),
                path: own.path,
                how,
                part_of: PartOf::Library,
            })
        };
        changed.map(planned).collect()
    }

    /// Works out common's files of one schema as the variant's parts leave them.
    fn schema(
        &self,
        common: &mut Kernel,
        whole: &mut Kernel,
        target: &Target,
        parts: Vec<Piece>,
    ) -> Result<Vec<Planned>, Error> {
        let files = common.parts(target).unwrap_or_default();
        let own = schema::own(&files, &self.project.directory);
        let paths: Vec<PathBuf> = own.iter().map(|(path, _)| path.clone()).collect();
        let package = compact::class_packages(whole, target)?;
        let mut merging = schema::Common {
            target,
            package: &package,
            own,
            folder: self.folder_for(target, &paths, &common.files()),
            left: Vec::new(),
        };
        for piece in parts {
            if let Part::Schema(part) = piece.part {
                merging.adopt(piece.package.as_deref(), *part);
            }
        }
        let mut planned: Vec<Planned> = Vec::new();
        for left in merging.left {
            let how = if left.merged { How::Merged } else { How::New };
            let text = format!(
                "{}{}",
                leading_comments(&left.path),
                change::yaml(&left.part)?
            );
            // A file added to twice is written once, as it is left.
            planned.retain(|held| held.path != left.path);
            planned.push(Planned {
                path: left.path,
                text,
                how,
                part_of: PartOf::Library,
            });
        }
        Ok(planned)
    }

    /// Works out every file of common's that adopting writes: its schemas' and models' as the
    /// variant's compacted parts leave them, and the test files the variant changes.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when the variant changes what the bench cannot write in common, and
    /// [`Error::Project`] when Gulliver cannot read the variant.
    fn plan(&self) -> Result<Vec<Planned>, Error> {
        let pieces = compact::pieces_of_shared(self.project, &self.name)?;
        let mut common = Kernel::open(&self.directory, Reading::default())?;
        let mut whole = Kernel::open(&self.directory, self.reading())?;
        let mut by_target: Vec<(Target, Vec<Piece>)> = Vec::new();
        for piece in pieces {
            match by_target
                .iter_mut()
                .find(|(target, _)| *target == piece.target)
            {
                Some((_, held)) => held.push(piece),
                None => by_target.push((piece.target.clone(), vec![piece])),
            }
        }
        let mut planned = Vec::new();
        for (target, parts) in by_target {
            planned.extend(match target.kind {
                Kind::Model => self.model(&mut common, &mut whole, &target, &parts)?,
                Kind::Schema => self.schema(&mut common, &mut whole, &target, parts)?,
            });
        }
        planned.extend(self.tests()?);
        planned.extend(self.texts()?);
        planned.extend(self.views()?);
        Ok(planned)
    }

    /// Returns the texts the variant holds, each as common's text of that name is to be.
    fn texts(&self) -> Result<Vec<Planned>, Error> {
        let texts = texts::in_folder(&self.shared.join(TEXTS_FOLDER));
        self.carried(texts, &self.project.texts)
    }

    /// Returns the saved views the variant holds, each as common's view of that name is to be.
    fn views(&self) -> Result<Vec<Planned>, Error> {
        let views = saved::in_folder(&self.shared.join(VIEWS_FOLDER));
        self.carried(views, &self.project.views)
    }

    /// Returns files the variant holds that go into common whole, each as common's file of that
    /// name is to be in `folder`.
    fn carried(&self, files: Vec<PathBuf>, folder: &Path) -> Result<Vec<Planned>, Error> {
        let planned = |from: PathBuf| {
            let path = folder.join(from.file_name().unwrap_or_default());
            let how = if path.is_file() {
                How::Replaced
            } else {
                How::New
            };
            let text = std::fs::read_to_string(&from).map_err(|problem| failed(&from, problem))?;
            Ok(Planned {
                path,
                text,
                how,
                part_of: PartOf::Texts,
            })
        };
        files.into_iter().map(planned).collect()
    }

    /// Returns the test files the variant changes, each as common's file of that name is to be.
    fn tests(&self) -> Result<Vec<Planned>, Error> {
        let files = tested::files(self.project, Some(&self.shared));
        let changed = files.into_iter().filter_map(|file| {
            let how = if file.common.is_some() {
                How::Replaced
            } else {
                How::New
            };
            Some((file.variant?, self.project.tests.join(&file.name), how))
        });
        let planned = |(from, path, how): (PathBuf, PathBuf, How)| {
            let text = std::fs::read_to_string(&from).map_err(|problem| failed(&from, problem))?;
            Ok(Planned {
                path,
                text,
                how,
                part_of: PartOf::Tests,
            })
        };
        changed.map(planned).collect()
    }
}

/// Common's files as they would be, written where nothing reads them, and what is needed to
/// put common back as it was.
struct Staged {
    /// The folder they are in. It is taken away when this is dropped.
    folder: PathBuf,
    /// Each planned file's copy in the folder, in the order they were planned.
    copies: Vec<PathBuf>,
}

impl Drop for Staged {
    fn drop(&mut self) {
        // A folder that cannot be taken away is left beside the variants, where it does no
        // harm: its name begins with a dot, so nothing reads it.
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Staged {
    /// Writes the planned files into a folder beside the variants whose name begins with a dot.
    fn write(adoption: &Adoption, planned: &[Planned]) -> Result<Staged, Error> {
        let folder = adoption
            .project
            .variants
            .join(format!(".{}-adopting", adoption.name));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).map_err(|problem| failed(&folder, problem))?;
        let mut staged = Staged {
            folder,
            copies: Vec::new(),
        };
        for (number, file) in (1..).zip(planned) {
            let name = file.path.file_name().unwrap_or_default().to_string_lossy();
            let copy = staged.folder.join(format!("{number:04}-{name}"));
            std::fs::write(&copy, &file.text).map_err(|problem| failed(&copy, problem))?;
            staged.copies.push(copy);
        }
        Ok(staged)
    }

    /// Returns how Gulliver reads common as it would be: each of the library's files, with the
    /// copy in place of one that is written again, and then the new files. Test files are no
    /// part of the library.
    fn reading(&self, library: &[PathBuf], planned: &[Planned]) -> Reading {
        let of_library = planned.iter().zip(&self.copies);
        let copies: Vec<(&Path, &PathBuf)> = of_library
            .filter(|(planned, _)| planned.part_of == PartOf::Library)
            .map(|(planned, copy)| (planned.path.as_path(), copy))
            .collect();
        let mut read: Vec<&PathBuf> = Vec::new();
        for file in library {
            let copy = copies.iter().find(|(path, _)| same_file(path, file));
            read.push(copy.map_or(file, |(_, copy)| *copy));
        }
        let in_library = |path: &Path| library.iter().any(|held| same_file(path, held));
        let new = copies.iter().filter(|(path, _)| !in_library(path));
        read.extend(new.map(|(_, copy)| *copy));
        Reading {
            instead: read.iter().map(|file| file.display().to_string()).collect(),
            after: Vec::new(),
        }
    }
}

/// Returns whether two paths are the same file, however each is written.
fn same_file(one: &Path, other: &Path) -> bool {
    let whole = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    whole(one) == whole(other)
}

/// What common held before its files were written, so that it can be put back.
#[derive(Default)]
struct Before {
    /// Each file written, with what it held, if it was there.
    files: Vec<(PathBuf, Option<Vec<u8>>)>,
    /// The folders made for new files.
    folders: Vec<PathBuf>,
}

impl Before {
    /// Writes each planned file in its place, keeping what was there.
    fn write(planned: &[Planned]) -> Result<Before, Error> {
        let mut before = Before::default();
        for file in planned {
            let held = std::fs::read(&file.path).ok();
            before.files.push((file.path.clone(), held));
            if let Err(problem) = before.write_one(file) {
                before.put_back();
                return Err(failed(&file.path, problem));
            }
        }
        Ok(before)
    }

    /// Writes one planned file, making its folder if it is not there.
    fn write_one(&mut self, file: &Planned) -> std::io::Result<()> {
        if let Some(folder) = file.path.parent().filter(|folder| !folder.is_dir()) {
            std::fs::create_dir_all(folder)?;
            self.folders.push(folder.to_path_buf());
        }
        std::fs::write(&file.path, &file.text)
    }

    /// Puts every file back as it was: what was there is written again, and a file that was not
    /// there is taken away, with the folder made for it.
    fn put_back(&self) {
        for (path, held) in &self.files {
            // A file that cannot be put back is left as adopting wrote it; the answer says
            // that nothing was kept, and the proof that failed says what differs.
            let _ = match held {
                Some(bytes) => std::fs::write(path, bytes),
                None => std::fs::remove_file(path),
            };
        }
        for folder in &self.folders {
            let _ = std::fs::remove_dir(folder);
        }
    }
}

/// Takes the variant's folder out of `variants/`: its change files, what it says it is for, its
/// test files, its texts and its saved views. Anything else a person put there is left, and the folder with it.
fn take_away(shared: &Path) {
    let (tests, of_texts) = (shared.join(TESTS_FOLDER), shared.join(TEXTS_FOLDER));
    let of_views = shared.join(VIEWS_FOLDER);
    let mut files = variant::change_files(shared);
    crate::library::test_files(&tests, &mut files);
    files.extend(texts::in_folder(&of_texts));
    files.extend(saved::in_folder(&of_views));
    files.push(shared.join(ABOUT_FILE));
    for file in files {
        let _ = std::fs::remove_file(file);
    }
    for folder in [
        tests.as_path(),
        of_texts.as_path(),
        of_views.as_path(),
        shared,
    ] {
        let _ = std::fs::remove_dir(folder);
    }
}

/// Folds a shared variant into common, or says what doing so would do.
///
/// # Errors
///
/// [`Error::Invalid`] for common, for a variant that is not shared, and when the variant holds
/// something the bench cannot write into common; [`Error::Project`] when Gulliver cannot read
/// the variant or a file cannot be written.
pub fn adopt(project: &Project, person: &str, ask: &Ask) -> Result<Adopted, Error> {
    let Variant::Named(name) = &ask.variant else {
        return Err(Error::Invalid(
            "common is what variants are adopted into. Name a shared variant.".into(),
        ));
    };
    let shared = Folders::of(project, "", name).shared;
    if !shared.is_dir() {
        return Err(Error::Invalid(format!(
            "`{name}` is not shared. Only a shared variant is adopted: share it first."
        )));
    }
    let adoption = Adoption {
        project,
        directory: library_directory(project),
        name: name.clone(),
        shared,
    };
    let mut answer = Adopted {
        variant: name.clone(),
        outcome: Outcome::TestsUnmet,
        tests: tested::run(
            project,
            &adoption.directory,
            &adoption.reading(),
            Some(&adoption.shared),
        )?,
        files: Vec::new(),
        differs: Vec::new(),
        unread: Vec::new(),
        clashes: Vec::new(),
    };
    if answer.tests.iter().any(Tested::is_unmet) {
        return Ok(answer);
    }
    let planned = adoption.plan()?;
    let shown = |file: &Planned| AdoptedFile {
        file: project.shown(&file.path),
        how: file.how,
    };
    answer.files = planned.iter().map(shown).collect();

    // The proof, before anything of common's is written.
    let said = Graphs::of(&mut Kernel::open(&adoption.directory, adoption.reading())?)?;
    let mut common = Kernel::open(&adoption.directory, Reading::default())?;
    answer.clashes = clash::clashes(project, person, &mut common, name, &adoption.shared);
    let library = common.files();
    let staged = Staged::write(&adoption, &planned)?;
    let would_be = Kernel::open(&adoption.directory, staged.reading(&library, &planned));
    answer.differs = said.differences(&Graphs::of(&mut would_be.map_err(unreadable)?)?);
    let stopped = !answer.clashes.is_empty() && ask.clash == IfClash::Stop;
    answer.outcome = match (answer.differs.is_empty(), ask.write) {
        (false, _) => Outcome::NotTheSame,
        (true, _) if stopped => Outcome::IdsClash,
        (true, Write::No) => Outcome::Ready,
        (true, Write::Yes) => written(&adoption, &planned, &said, &mut answer)?,
    };
    Ok(answer)
}

/// Says that Gulliver could not read common's files as adopting would leave them.
fn unreadable(problem: Error) -> Error {
    Error::Invalid(format!(
        "nothing was adopted, because Gulliver could not read common's files as they would \
         be:\n{problem}"
    ))
}

/// Writes common's files, proves the library as it now is, and takes the variant away. If the
/// library does not say what the variant said, every file is put back.
fn written(
    adoption: &Adoption,
    planned: &[Planned],
    said: &Graphs,
    answer: &mut Adopted,
) -> Result<Outcome, Error> {
    let before = Before::write(planned)?;
    let now = Kernel::open(&adoption.directory, Reading::default());
    let now = now.and_then(|mut kernel| Ok((Graphs::of(&mut kernel)?, kernel.files())));
    let (graphs, library) = match now {
        Ok(read) => read,
        Err(problem) => {
            before.put_back();
            return Err(unreadable(problem));
        }
    };
    let differs = said.differences(&graphs);
    if differs.is_empty() {
        take_away(&adoption.shared);
        return Ok(Outcome::Adopted);
    }
    let is_read = |file: &Planned| library.iter().any(|held| same_file(held, &file.path));
    let new = planned
        .iter()
        .filter(|file| file.how == How::New && file.part_of == PartOf::Library);
    let unread: Vec<String> = new
        .filter(|file| !is_read(file))
        .map(|file| adoption.project.shown(&file.path))
        .collect();
    before.put_back();
    answer.differs = differs;
    answer.unread = unread;
    Ok(if answer.unread.is_empty() {
        Outcome::NotTheSame
    } else {
        Outcome::NotRead
    })
}
