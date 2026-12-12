//! Files that go with a version whole: its texts and its saved views.
//!
//! Each sort has a folder of its own in three places: common's in the project, a variant's in
//! `variants/<V>/`, and a person's in `changes/<person>/<V>/`. A variant is read with all three,
//! a file nearer the person standing in place of one of the same name further off. So such a
//! file is shared, compared and adopted with its variant.

use crate::Error;
use crate::compact::fit;
use crate::project::Project;
use crate::thing::Owner;
use crate::variant::{Folders, Variant};
use bench_view::Change;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// One sort of file that goes with a version whole.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sort {
    /// The folder a variant's files of this sort are in, as common's are in the project's.
    pub folder: &'static str,
    /// How a file's name ends, after its last `.` that is part of the name.
    pub ending: &'static str,
}

/// One file of a version, as its files of that name lie.
#[derive(Debug, Clone)]
pub(crate) struct Layered {
    /// Its name: the file's, without the ending.
    pub name: String,
    /// The file that is read: the person's own, else the shared variant's, else common's.
    pub path: PathBuf,
    /// Whose that file is.
    pub whose: Owner,
    /// Common's file of that name, when common has one.
    pub common: Option<PathBuf>,
}

impl Layered {
    /// Says how the file differs from common's of that name: added, changed or not at all.
    pub(crate) fn change(&self) -> Option<Change> {
        let Some(common) = &self.common else {
            return Some(Change::Added);
        };
        let same =
            common == &self.path || std::fs::read(common).ok() == std::fs::read(&self.path).ok();
        (!same).then_some(Change::Changed)
    }
}

impl Sort {
    /// Returns the name of the file that holds what is named so.
    pub(crate) fn file_name(&self, name: &str) -> String {
        format!("{name}.{}", self.ending)
    }

    /// Returns what a file is named: its file's name, without the ending.
    fn name_of(&self, file: &Path) -> Option<String> {
        let whole = file.file_name()?.to_str()?;
        let name = whole.strip_suffix(self.ending)?.strip_suffix('.')?;
        Some(name.to_string())
    }

    /// Lists the files of this sort in one folder, in name order.
    pub(crate) fn in_folder(&self, folder: &Path) -> Vec<PathBuf> {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let is_one = |path: &PathBuf| path.is_file() && self.name_of(path).is_some();
        let mut files: Vec<PathBuf> = entries.map(|entry| entry.path()).filter(is_one).collect();
        files.sort();
        files
    }

    /// Lists the files of a version as one person reads it, by name. `commons` is common's
    /// folder of them.
    pub(crate) fn files(
        &self,
        commons: &Path,
        project: &Project,
        person: &str,
        variant: &Variant,
    ) -> Vec<Layered> {
        let mut read = vec![(Owner::Common, commons.to_path_buf())];
        if let Variant::Named(name) = variant {
            let of_variant = Folders::of(project, person, name);
            read.push((Owner::Variant, of_variant.shared.join(self.folder)));
            read.push((Owner::Mine, of_variant.mine.join(self.folder)));
        }
        let mut files: Vec<Layered> = Vec::new();
        for (whose, folder) in read {
            let named = |path: PathBuf| Some((self.name_of(&path)?, path));
            for (name, path) in self.in_folder(&folder).into_iter().filter_map(named) {
                let common = (whose == Owner::Common).then(|| path.clone());
                match files.iter_mut().find(|file| file.name == name) {
                    Some(file) => (file.path, file.whose) = (path, whose),
                    None => files.push(Layered {
                        name,
                        path,
                        whose,
                        common,
                    }),
                }
            }
        }
        files.sort_by(|a, b| a.name.cmp(&b.name));
        files
    }

    /// Returns a number that changes whenever a file of the version is written, added or removed.
    pub(crate) fn fingerprint(
        &self,
        commons: &Path,
        project: &Project,
        person: &str,
        variant: &Variant,
    ) -> u64 {
        let mut hasher = DefaultHasher::new();
        for file in self.files(commons, project, person, variant) {
            let written = std::fs::metadata(&file.path)
                .and_then(|file| file.modified())
                .ok();
            (file.path, written).hash(&mut hasher);
        }
        hasher.finish()
    }
}

/// The longest name a file of a version may have.
const LONGEST_NAME: usize = 60;

/// Checks that a name will do for a text or a saved view: small letters, digits and `-`, and
/// not too long. `what` is the sort of thing it names, for the refusal.
///
/// # Errors
///
/// [`Error::Invalid`] when it will not do.
pub(crate) fn named<'a>(said: &'a str, what: &str) -> Result<&'a str, Error> {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let will_do = !said.is_empty() && said.len() <= LONGEST_NAME && said.chars().all(fits);
    will_do.then_some(said).ok_or_else(|| {
        Error::Invalid(format!(
            "`{said}` will not do as a {what}'s name. Use small letters, digits and `-`, at most \
             {LONGEST_NAME} of them."
        ))
    })
}

/// Makes a name from what something is called.
pub(crate) fn name_from(title: &str) -> String {
    let fitted = fit(title);
    let words = fitted.split('-').filter(|word| !word.is_empty());
    let name = words.collect::<Vec<&str>>().join("-");
    name.chars().take(LONGEST_NAME).collect()
}
