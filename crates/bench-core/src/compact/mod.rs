//! Compacting (DESIGN.md §4.6). A variant that has been worked on for a while is a long run of
//! small files. Compacting replaces them with the fewest that say the same thing: one for each
//! schema or model and package.
//!
//! **It is proved before it is written.** The new files are written beside the old ones first.
//! Gulliver then reads the variant from the old files and from the new, and every statement of
//! every schema and model is compared ([`crate::proof`]). If the two readings differ in anything,
//! nothing is replaced, and what differs is the answer.
//!
//! It works on a person's own changes to a variant, and on a shared variant. Only change files
//! are replaced: what the variant says it is for, and any other file in its folder, stays.

mod model;
mod schema;

pub(crate) use model::{bare, element_packages};
pub(crate) use schema::{Folded, class_packages, fold_parts};

use crate::Error;
use crate::change::{self, Heading};
use crate::commands::library_directory;
use crate::kernel::{Kernel, ModelPart, Reading, SchemaPart};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::proof::{Difference, Graphs};
use crate::variant::{self, Folders, Variant};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// The word a compacted file's name has where a change's has what the change did.
const COMPACT: &str = "compact";

/// Which of a variant's two folders is meant.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
    TS,
)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Of {
    /// The person's own changes to the variant, which nobody else reads.
    #[default]
    Mine,
    /// The shared variant, which everyone on the project reads.
    Shared,
}

/// What `compact` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The variant to compact, by name. `variants` lists them.
    pub variant: Variant,
    /// Which of its files: `mine`, the person's own changes to it, or `shared`, the variant as
    /// everyone reads it. `mine` if not said.
    #[serde(default)]
    pub of: Of,
}

/// What `compact` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Compacted {
    /// The variant.
    pub variant: String,
    /// Which of its files were to be compacted.
    pub of: Of,
    /// Whether the files were replaced. They are not when the new files do not say what the old
    /// ones did.
    pub written: bool,
    /// The files that were replaced, or would have been, as the project shows them.
    pub replaced: Vec<String>,
    /// The files that replaced them, or would have, as the project shows them.
    pub files: Vec<String>,
    /// Every statement the old files make and the new do not, and the other way about. Nothing,
    /// when the files were replaced: that is the proof.
    pub differs: Vec<Difference>,
}

/// Returns whether a change file was written by compacting, and so holds more than one change.
pub(crate) fn is_compacted(file: &Path) -> bool {
    let name = file.file_name().and_then(|name| name.to_str());
    let after_number = name.and_then(|name| name.split_once('-'));
    after_number.is_some_and(|(_, rest)| rest.starts_with(&format!("{COMPACT}-")))
}

/// Lists which of a variant's folders have something to gain from compacting: more than one
/// change file, and among them one that compacting did not write.
pub(crate) fn offered(folders: &Folders) -> Vec<Of> {
    let loose = |folder: &Path| {
        let files = variant::change_files(folder);
        files.len() > 1 && files.iter().any(|file| !is_compacted(file))
    };
    let both = [(Of::Mine, &folders.mine), (Of::Shared, &folders.shared)];
    let offered = both.into_iter().filter(|(_, folder)| loose(folder));
    offered.map(|(of, _)| of).collect()
}

/// What one compacted file says: a part of a model, or of a schema.
pub(crate) enum Part {
    /// A model's difference: what is declared, and what is taken away.
    Model(Box<ModelPart>),
    /// A schema's declarations.
    Schema(Box<SchemaPart>),
}

/// One compacted file before it is written: a schema or model, a package of it, and what the
/// file is to say.
pub(crate) struct Piece {
    /// The schema or model.
    pub(crate) target: Target,
    /// The package, or nothing for what is in none.
    pub(crate) package: Option<String>,
    /// What it says.
    pub(crate) part: Part,
}

/// Works out what a shared variant says as the fewest parts: what compacting it would write.
/// Nothing is written.
///
/// # Errors
///
/// [`Error::Invalid`] when the variant shares no changes, or holds something the bench cannot
/// write again; [`Error::Project`] when Gulliver cannot read it.
pub(crate) fn pieces_of_shared(project: &Project, name: &str) -> Result<Vec<Piece>, Error> {
    let shared = Folders::of(project, "", name).shared;
    let compaction = Compaction {
        person: String::new(),
        variant: name.to_string(),
        of: Of::Shared,
        old: variant::change_files(&shared),
        folder: shared,
        beneath: Vec::new(),
        above: Vec::new(),
    };
    compaction.pieces(&library_directory(project))
}

/// One file a compaction writes.
#[derive(Debug, Clone)]
struct NewFile {
    /// Its name, numbered in the order it is read.
    name: String,
    /// What it says, with its first comment.
    text: String,
}

/// A folder of new files that is taken away again when it is done with, whatever came of it.
struct Staging(PathBuf);

impl Drop for Staging {
    fn drop(&mut self) {
        // A folder that cannot be taken away is left beside the variant, where it does no harm:
        // its name begins with a dot, so nothing reads it.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A compaction settled and not yet made: which files are to be replaced, and what is read
/// before and after them.
struct Compaction {
    /// Who asked.
    person: String,
    /// The variant's name.
    variant: String,
    /// Which of its folders.
    of: Of,
    /// The folder whose change files are replaced.
    folder: PathBuf,
    /// The variant's folder read before it, if there is one.
    beneath: Vec<PathBuf>,
    /// The variant's folder read after it, if there is one.
    above: Vec<PathBuf>,
    /// The change files to replace, oldest first.
    old: Vec<PathBuf>,
}

/// Says that a file could not be written, moved or taken away.
fn failed(path: &Path, problem: std::io::Error) -> Error {
    Error::Project(format!(
        "{} could not be written: {problem}",
        path.display()
    ))
}

/// Returns how Gulliver reads common with these folders after it.
fn reading<'a>(folders: impl Iterator<Item = &'a PathBuf>) -> Reading {
    Reading {
        instead: Vec::new(),
        after: folders.map(|folder| folder.display().to_string()).collect(),
    }
}

/// Makes a name fit to be part of a file's name.
pub(crate) fn fit(name: &str) -> String {
    let fit = |c: char| match c {
        c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
        _ => '-',
    };
    name.chars().map(fit).collect()
}

impl Compaction {
    /// Settles what a call asks to have compacted.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] for common, and when there is nothing in the folder to compact.
    fn plan(project: &Project, person: &str, ask: &Ask) -> Result<Compaction, Error> {
        let Variant::Named(name) = &ask.variant else {
            return Err(Error::Invalid(
                "common has no changes to compact. Name a variant.".into(),
            ));
        };
        let Folders { shared, mine } = Folders::of(project, person, name);
        let there = |folder: &PathBuf| Some(folder.clone()).filter(|folder| folder.is_dir());
        let (folder, beneath, above) = match ask.of {
            Of::Mine => (mine, there(&shared), None),
            Of::Shared => (shared, None, there(&mine)),
        };
        let old = variant::change_files(&folder);
        let whose = match ask.of {
            Of::Mine => format!("you have no changes of your own in `{name}`"),
            Of::Shared => format!("`{name}` is not shared, or shares no changes"),
        };
        if old.is_empty() {
            return Err(Error::Invalid(format!("{whose} to compact.")));
        }
        if old.iter().all(|file| is_compacted(file)) {
            return Err(Error::Invalid(format!(
                "`{name}` is compact already: nothing has changed in it since it was compacted."
            )));
        }
        Ok(Compaction {
            person: person.to_string(),
            variant: name.clone(),
            of: ask.of,
            folder,
            beneath: beneath.into_iter().collect(),
            above: above.into_iter().collect(),
            old,
        })
    }

    /// Returns the old files that are parts of one schema or model.
    fn files_of(&self, target: &Target) -> Vec<PathBuf> {
        let of_it = |file: &&PathBuf| change::target_of(file).as_ref() == Some(target);
        self.old.iter().filter(of_it).cloned().collect()
    }

    /// Writes the first comment of a new file: who made the changes it holds, when they were
    /// compacted, and what it is.
    fn heading(&self, target: &Target, package: Option<&str>, files: &[PathBuf]) -> String {
        let headings: Vec<Heading> = files.iter().map(|file| Heading::read(file)).collect();
        let mut who: BTreeSet<&str> = headings.iter().flat_map(Heading::writers).collect();
        if who.is_empty() {
            who.insert(&self.person);
        }
        let who: Vec<&str> = who.into_iter().collect();
        let within = package.map(|package| format!(", in {package}"));
        format!(
            "# {}, {}: the changes to `{}`{}, compacted\n",
            who.join(change::AND),
            change::now(),
            target.id,
            within.unwrap_or_default()
        )
    }

    /// Works out the files that say what the old ones do: for each schema and model they
    /// change, one for each package.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when the old files hold something the bench cannot write again, and
    /// [`Error::Project`] when Gulliver cannot read the variant.
    fn files(&self, directory: &Path) -> Result<Vec<NewFile>, Error> {
        let mut new: Vec<NewFile> = Vec::new();
        let mut headed: Vec<Target> = Vec::new();
        for piece in self.pieces(directory)? {
            let files = self.files_of(&piece.target);
            let text = match &piece.part {
                Part::Model(part) => change::yaml(part)?,
                Part::Schema(part) => change::yaml(part)?,
            };
            // What the changes broke when they were made, and the ids they gave in place of
            // others, are kept with the first of their files.
            let first = !headed.contains(&piece.target);
            let broke: String = files
                .iter()
                .filter(|_| first)
                .map(|file| Heading::read(file).kept())
                .collect();
            headed.push(piece.target.clone());
            let heading = self.heading(&piece.target, piece.package.as_deref(), &files);
            let within = piece.package.map(|package| format!("-{}", fit(&package)));
            let name = format!(
                "{:04}-{COMPACT}-{}{}.{}.yaml",
                new.len() + 1,
                fit(&piece.target.id),
                within.unwrap_or_default(),
                piece.target.kind
            );
            new.push(NewFile {
                name,
                text: format!("{heading}{broke}{text}"),
            });
        }
        Ok(new)
    }

    /// Works out what the old files say as the fewest parts: for each schema and model they
    /// change, one for each package.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when the old files hold something the bench cannot write again, and
    /// [`Error::Project`] when Gulliver cannot read the variant.
    fn pieces(&self, directory: &Path) -> Result<Vec<Piece>, Error> {
        let mut beneath = Kernel::open(directory, reading(self.beneath.iter()))?;
        let with = self.beneath.iter().chain([&self.folder]);
        let mut whole = Kernel::open(directory, reading(with))?;
        let mut targets: Vec<Target> = Vec::new();
        for target in self.old.iter().filter_map(|file| change::target_of(file)) {
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        let mut pieces: Vec<Piece> = Vec::new();
        for target in targets {
            let files = self.files_of(&target);
            match target.kind {
                Kind::Model => {
                    let parts = model::difference(&mut beneath, &mut whole, &target, &files)?;
                    pieces.extend(parts.into_iter().map(|(package, part)| Piece {
                        target: target.clone(),
                        package,
                        part: Part::Model(Box::new(part)),
                    }));
                }
                Kind::Schema => {
                    let parts = schema::folded(&mut whole, &target, &files)?;
                    pieces.extend(parts.into_iter().map(|folded| Piece {
                        target: target.clone(),
                        package: folded.package,
                        part: Part::Schema(Box::new(folded.part)),
                    }));
                }
            }
        }
        Ok(pieces)
    }

    /// Returns the folder new files are written into before they are proved: beside the folder
    /// they are to go into, under a name that begins with a dot, so that nothing reads it as a
    /// variant.
    fn staging(&self) -> PathBuf {
        self.folder
            .with_file_name(format!(".{}-compacting", self.variant))
    }

    /// Writes the new files beside the old ones.
    fn stage(&self, files: &[NewFile]) -> Result<Staging, Error> {
        let staging = Staging(self.staging());
        let _ = std::fs::remove_dir_all(&staging.0);
        std::fs::create_dir_all(&staging.0).map_err(|problem| failed(&staging.0, problem))?;
        for file in files {
            let path = staging.0.join(&file.name);
            std::fs::write(&path, &file.text).map_err(|problem| failed(&path, problem))?;
        }
        Ok(staging)
    }

    /// Reads the variant from the old files and from the new, and lists every statement only
    /// one of the readings makes. It is read as everyone reads it and, where the person has
    /// changes of their own above the folder, as they read it too.
    fn prove(&self, directory: &Path, staging: &Staging) -> Result<Vec<Difference>, Error> {
        let tops: Vec<&[PathBuf]> = match self.above.is_empty() {
            true => vec![&[]],
            false => vec![&[], &self.above],
        };
        for top in tops {
            let read = |folder: &PathBuf| -> Result<Graphs, Error> {
                let folders = self.beneath.iter().chain([folder]).chain(top);
                Graphs::of(&mut Kernel::open(directory, reading(folders))?)
            };
            let differs = read(&self.folder)?.differences(&read(&staging.0)?);
            if !differs.is_empty() {
                return Ok(differs);
            }
        }
        Ok(Vec::new())
    }

    /// Puts the new files in place of the old.
    fn replace(&self, staging: &Staging, files: &[NewFile]) -> Result<(), Error> {
        for old in &self.old {
            std::fs::remove_file(old).map_err(|problem| failed(old, problem))?;
        }
        for file in files {
            let (from, to) = (staging.0.join(&file.name), self.folder.join(&file.name));
            std::fs::rename(&from, &to).map_err(|problem| failed(&to, problem))?;
        }
        Ok(())
    }

    /// Proves the new files against the old and, if they say the same, puts them in place.
    /// Returns what differs: nothing, when the files were replaced.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when Gulliver cannot read the new files, which are then not kept, and
    /// [`Error::Project`] when a file cannot be written.
    fn prove_and_replace(
        &self,
        directory: &Path,
        files: &[NewFile],
    ) -> Result<Vec<Difference>, Error> {
        let staging = self.stage(files)?;
        let differs = self.prove(directory, &staging).map_err(|problem| {
            Error::Invalid(format!(
                "nothing was compacted, because Gulliver could not read the compacted files:\n\
                 {problem}"
            ))
        })?;
        if differs.is_empty() {
            self.replace(&staging, files)?;
        }
        Ok(differs)
    }
}

/// Compacts a variant's change files into the fewest that say the same, if they can be proved
/// to.
///
/// # Errors
///
/// [`Error::Invalid`] for common, when there is nothing to compact, and when the files hold
/// something the bench cannot write again; [`Error::Project`] when Gulliver cannot read the
/// variant or a file cannot be written.
pub fn compact(project: &Project, person: &str, ask: &Ask) -> Result<Compacted, Error> {
    let compaction = Compaction::plan(project, person, ask)?;
    let directory = library_directory(project);
    let files = compaction.files(&directory)?;
    let differs = compaction.prove_and_replace(&directory, &files)?;
    let shown = |path: PathBuf| project.shown(&path);
    Ok(Compacted {
        variant: compaction.variant.clone(),
        of: compaction.of,
        written: differs.is_empty(),
        replaced: compaction.old.iter().cloned().map(shown).collect(),
        files: files
            .iter()
            .map(|file| shown(compaction.folder.join(&file.name)))
            .collect(),
        differs,
    })
}
