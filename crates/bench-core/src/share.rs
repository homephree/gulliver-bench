//! Sharing a variant (DESIGN.md §4.5): a person's changes to it are moved from
//! `changes/<person>/<variant>/` into `variants/<variant>/`, numbered after what is there, where
//! everyone on the project reads them. It is a fold like any other, so the later one wins; what it
//! would overrule that someone else put there is found first, and nothing is written over it
//! unless the person says so.

use crate::Error;
use crate::change::{Heading, number, target_of};
use crate::commands::{Desk, library_directory};
use crate::compare::{Change, Comparison, Detail, Said, ThingCompared, What};
use crate::kernel::{Kernel, Reading, short};
use crate::library::Target;
use crate::project::Project;
use crate::saved::{self, VIEWS_FOLDER};
use crate::tested::TESTS_FOLDER;
use crate::texts::{self, TEXTS_FOLDER};
use crate::variant::{self, ABOUT_FILE, DRAFT, Folders, Variant};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// What to do when sharing would overrule what someone else put in the variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum IfOverrules {
    /// Write nothing, and list what would be overruled.
    #[default]
    Stop,
    /// Share all the same: the later fold wins.
    Write,
}

/// What `share` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The variant whose changes of the person's own are to be shared.
    pub variant: Variant,
    /// The name to share it under, for a variant that is not shared yet. `draft` must be given
    /// one; any other keeps its own name without it.
    pub name: Option<Variant>,
    /// What the variant is for, in a line, for one that is not shared yet. Without it, what it
    /// already says.
    pub about: Option<String>,
    /// What to do when this would overrule what someone else put in the variant: `stop` (write
    /// nothing and list it) or `write`. `stop` if not said.
    #[serde(default)]
    pub overrule: IfOverrules,
}

/// One thing a fold would overrule: something the shared variant says, put there by someone
/// else, that the person's changes say otherwise.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Overrule {
    /// The schema or model the thing is in, as a command takes it.
    pub target: String,
    /// The thing's id in full.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it is about the thing: a property, a link, its name, or the thing itself.
    pub what: What,
    /// The property's or the link's name.
    pub property: String,
    /// What the shared variant says now.
    pub theirs: Vec<String>,
    /// What it would say after the fold.
    pub yours: Vec<String>,
    /// Who put it there, where the shared files say. A file written by hand may not.
    pub by: Vec<String>,
}

/// What `share` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Shared {
    /// The name the variant is shared under.
    pub variant: String,
    /// Whether the changes were shared. They are not when something would be overruled and the
    /// call did not say to write all the same.
    pub written: bool,
    /// The files as they are in the shared variant, or would be, as the project shows them.
    pub files: Vec<String>,
    /// What the fold overrules that someone else put there.
    pub overrules: Vec<Overrule>,
}

/// A fold worked out and not yet written: which files go where.
struct Fold {
    /// The variant's name as the person has it.
    from: String,
    /// The name it is shared under.
    to: String,
    folders: Folders,
    /// The shared folder the files go into.
    into: PathBuf,
    /// What the shared variant is for, where nothing there says yet.
    about: String,
    /// Each file with the place it moves to.
    moves: Vec<(PathBuf, PathBuf)>,
}

/// Settles the name a variant is shared under.
fn shared_name(project: &Project, person: &str, from: &str, ask: &Ask) -> Result<String, Error> {
    let is_shared = project.variants.join(from).is_dir();
    match (&ask.name, is_shared) {
        (Some(Variant::Common), _) => Err(Error::Invalid(
            "`common` is what everyone works from, and cannot be a variant's name.".into(),
        )),
        (Some(Variant::Named(new)), _) if new == from => Ok(from.to_string()),
        (Some(Variant::Named(_)), true) => Err(Error::Invalid(format!(
            "`{from}` is shared already, and keeps its name."
        ))),
        (Some(Variant::Named(new)), false) if Folders::of(project, person, new).exist() => {
            Err(Error::Invalid(format!(
                "there is already a variant named `{new}`. `variants` lists them."
            )))
        }
        (Some(Variant::Named(new)), false) => Ok(new.clone()),
        (None, false) if from == DRAFT => Err(Error::Invalid(format!(
            "`{DRAFT}` is where first changes go. Give it a name of its own to share it under, \
             as `name`."
        ))),
        (None, _) => Ok(from.to_string()),
    }
}

/// Lists the files of a person's that go with a variant whole and not as numbered changes: the
/// test files they changed, the texts they wrote and the views they saved. Each is given with its place under the
/// variant's folder.
fn carried(mine: &Path) -> Vec<(PathBuf, PathBuf)> {
    let mut files = Vec::new();
    crate::library::test_files(&mine.join(TESTS_FOLDER), &mut files);
    files.extend(texts::in_folder(&mine.join(TEXTS_FOLDER)));
    files.extend(saved::in_folder(&mine.join(VIEWS_FOLDER)));
    let placed = |file: PathBuf| Some((file.strip_prefix(mine).ok()?.to_path_buf(), file));
    files.into_iter().filter_map(placed).collect()
}

/// Returns a change file's name without the number it begins with.
fn unnumbered(file: &Path) -> &str {
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    match (number(file), name.split_once('-')) {
        (Some(_), Some((_, rest))) => rest,
        _ => name,
    }
}

impl Fold {
    /// Works out a fold: the person's change files of a variant, each with its place in the
    /// shared folder, numbered after what is there.
    fn plan(project: &Project, person: &str, ask: &Ask) -> Result<Fold, Error> {
        let Variant::Named(from) = &ask.variant else {
            return Err(Error::Invalid(
                "common is everyone's already. Name a variant to share.".into(),
            ));
        };
        let folders = Folders::of(project, person, from);
        let files = variant::change_files(&folders.mine);
        let carried = carried(&folders.mine);
        if files.is_empty() && carried.is_empty() {
            return Err(Error::Invalid(format!(
                "you have no changes of your own in `{from}` to share."
            )));
        }
        let to = shared_name(project, person, from, ask)?;
        let into = project.variants.join(&to);
        let there = variant::change_files(&into);
        let last = there
            .iter()
            .filter_map(|file| number(file))
            .max()
            .unwrap_or(0);
        let place = |(at, file): (u32, &PathBuf)| {
            let name = format!("{:04}-{}", last + at + 1, unnumbered(file));
            (file.clone(), into.join(name))
        };
        // What `draft` says of itself is a placeholder, not what the variant is for.
        let kept = if from == DRAFT {
            String::new()
        } else {
            variant::about(&folders.mine)
        };
        // A test file or a text of the person's takes the place of the variant's of that name.
        let in_place = |(place, file): (PathBuf, PathBuf)| (file, into.join(place));
        let moves = (0..).zip(&files).map(place);
        Ok(Fold {
            about: ask.about.clone().unwrap_or(kept),
            from: from.clone(),
            to,
            moves: moves.chain(carried.into_iter().map(in_place)).collect(),
            folders,
            into,
        })
    }

    /// Writes the fold: moves each file, says what the shared variant is for if nothing does, and
    /// takes the person's folder away when nothing is left in it.
    fn write(&self) -> Result<(), Error> {
        let failed = |path: &Path, problem: std::io::Error| {
            Error::Project(format!(
                "{} could not be written: {problem}",
                path.display()
            ))
        };
        if !self.into.join(ABOUT_FILE).is_file() {
            variant::begin(&self.into, &self.about)?;
        }
        for (from, to) in &self.moves {
            let folder = to.parent().map(std::fs::create_dir_all).unwrap_or(Ok(()));
            let moved = folder.and_then(|()| std::fs::rename(from, to));
            moved.map_err(|problem| failed(to, problem))?;
        }
        let mine = &self.folders.mine;
        // The folders the person's test files, texts and saved views were in are empty now, or are left with
        // what is in them.
        for folder in [TESTS_FOLDER, TEXTS_FOLDER, VIEWS_FOLDER] {
            let _ = std::fs::remove_dir(mine.join(folder));
        }
        let about = mine.join(ABOUT_FILE);
        let left = std::fs::read_dir(mine).map_err(|problem| failed(mine, problem))?;
        if left.flatten().all(|entry| entry.path() == about) {
            // Nothing of the person's is left in the variant; a folder that cannot be taken away
            // is an empty variant of their own, which does no harm.
            let _ = std::fs::remove_file(&about);
            let _ = std::fs::remove_dir(mine);
        }
        Ok(())
    }
}

/// Shares a person's changes to a variant, unless that would overrule what someone else put
/// there and the call did not say to write all the same.
///
/// # Errors
///
/// [`Error::Invalid`] for common, when the person has nothing of their own in the variant, and
/// when the name to share under will not do; [`Error::Project`] when Gulliver cannot read the
/// variant or a file cannot be moved.
pub fn share(desk: &mut Desk, person: &str, ask: &Ask) -> Result<Shared, Error> {
    let fold = Fold::plan(&desk.project, person, ask)?;
    let overrules = overrules(desk, person, &fold)?;
    let written = overrules.is_empty() || ask.overrule == IfOverrules::Write;
    if written {
        fold.write()?;
    }
    let shown = |(_, to): &(PathBuf, PathBuf)| desk.project.shown(to);
    Ok(Shared {
        variant: fold.to.clone(),
        written,
        files: fold.moves.iter().map(shown).collect(),
        overrules,
    })
}

/// Finds what a fold would overrule, by reading three versions: common, the shared variant as
/// it stands, and the shared variant with the person's changes. What the first two differ in is
/// what the shared variant put there; what the last two differ in is what the fold does.
fn overrules(desk: &mut Desk, person: &str, fold: &Fold) -> Result<Vec<Overrule>, Error> {
    let shared = &fold.folders.shared;
    if !shared.is_dir() {
        return Ok(Vec::new());
    }
    let mut targets: Vec<Target> = Vec::new();
    for target in fold.moves.iter().filter_map(|(file, _)| target_of(file)) {
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    let standing = Reading {
        instead: Vec::new(),
        after: vec![shared.display().to_string()],
    };
    let mut standing = Kernel::open(&library_directory(&desk.project), standing)?;
    let authors = Authors::of(shared);
    let mut found = Vec::new();
    for target in &targets {
        // A schema or model that a version does not have says nothing in it.
        let (_, common) = desk.reading(person, &Variant::Common)?;
        let common = Said::of(common, target).unwrap_or_default();
        let theirs = Said::of(&mut standing, target).unwrap_or_default();
        let (_, mine) = desk.reading(person, &Variant::Named(fold.from.clone()))?;
        let mine = Said::of(mine, target).unwrap_or_default();
        let put_there = Comparison::between(&common, &theirs);
        let folded = Comparison::between(&theirs, &mine);
        for thing in folded.things() {
            let Some(by) = authors.others(&thing.id, person) else {
                continue;
            };
            let standing = put_there.of(&thing.id);
            let clashes = standing
                .map(|theirs| clashes(theirs, thing))
                .unwrap_or_default();
            found.extend(clashes.into_iter().map(|detail| Overrule {
                target: target.to_string(),
                id: thing.id.clone(),
                name: thing.name.clone(),
                what: detail.what,
                property: detail.name,
                theirs: detail.before,
                yours: detail.after,
                by: by.clone(),
            }));
        }
    }
    Ok(found)
}

/// Lists where what a fold does to a thing meets what the shared variant did to it. `theirs` is
/// the thing as the shared variant changed common; `mine` is the thing as the fold changes the
/// shared variant.
fn clashes(theirs: &ThingCompared, mine: &ThingCompared) -> Vec<Detail> {
    let whole = |before: &[&str], after: &[&str]| Detail {
        what: What::Thing,
        name: String::new(),
        before: before.iter().map(|word| word.to_string()).collect(),
        after: after.iter().map(|word| word.to_string()).collect(),
    };
    let name = mine.name.as_str();
    match (theirs.change, mine.change) {
        // They took it away and the fold puts it back, or the other way about.
        (Change::Removed, _) => vec![whole(&[], &[name])],
        (_, Change::Removed) => vec![whole(&[name], &[])],
        // The whole of a thing they added is theirs: whatever of it the fold says otherwise.
        (Change::Added, _) => {
            let said = |detail: &&Detail| !detail.before.is_empty();
            mine.details.iter().filter(said).cloned().collect()
        }
        // Of a thing they changed, what they changed is theirs.
        (Change::Changed, _) => {
            let theirs_too = |detail: &&Detail| {
                let same = |other: &Detail| other.what == detail.what && other.name == detail.name;
                theirs.details.iter().any(same)
            };
            mine.details.iter().filter(theirs_too).cloned().collect()
        }
    }
}

/// Who wrote each file of a shared variant, with the file's text. A file has one writer, or
/// after compacting several, or says nothing of who wrote it.
struct Authors(Vec<(Vec<String>, String)>);

impl Authors {
    /// Reads the change files of a shared variant.
    fn of(shared: &Path) -> Authors {
        let read = |file: PathBuf| {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let writers = Heading::read(&file).writers().map(str::to_string).collect();
            (writers, text)
        };
        Authors(
            variant::change_files(shared)
                .into_iter()
                .map(read)
                .collect(),
        )
    }

    /// Returns who, other than this person, wrote the shared files that name a thing. `None`
    /// when every file that names it is this person's own: there is then nobody to overrule. A
    /// file that does not say who wrote it is somebody else's, and adds no name.
    fn others(&self, id: &str, person: &str) -> Option<Vec<String>> {
        let named = short(id);
        let naming = self.0.iter().filter(|(_, text)| text.contains(named));
        let writers: Vec<&Vec<String>> = naming.map(|(writers, _)| writers).collect();
        let only_mine = |writers: &&Vec<String>| writers.as_slice() == [person];
        if !writers.is_empty() && writers.iter().all(only_mine) {
            return None;
        }
        let others = writers.into_iter().flatten();
        let names: BTreeSet<&String> = others.filter(|who| *who != person).collect();
        Some(names.into_iter().cloned().collect())
    }
}
