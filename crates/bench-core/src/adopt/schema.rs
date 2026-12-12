//! Adopting a schema: the variant's declarations made common's own.
//!
//! A compacted part of a schema only declares, and Gulliver reads the parts of a schema
//! together. Where common has a file in the project that holds that package of the schema and
//! nothing else, the part is folded into it, as compacting folds. Otherwise the part joins
//! common as a file of its own: `<schema>-<package>.schema.yaml`, beside common's other files
//! of the schema or in the project's `schemas/`.
//!
//! No file outside the project is ever written: a schema read from a checkout beside the
//! project gains a file in the project.

use crate::compact::{Folded, fit, fold_parts};
use crate::kernel::{self, SchemaPart};
use crate::library::Target;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// One of common's files of a schema, as adopting leaves it.
pub(super) struct Left {
    /// Where it is, or is to be.
    pub(super) path: PathBuf,
    /// What it says.
    pub(super) part: SchemaPart,
    /// Whether common has the file already, and it is added to.
    pub(super) merged: bool,
}

/// Common's own files of one schema, as adopting adds to them.
pub(super) struct Common<'a> {
    /// The schema.
    pub(super) target: &'a Target,
    /// The package of each class, by the class's name, as the variant resolves.
    pub(super) package: &'a HashMap<String, String>,
    /// Its files that lie in the project and can be read, in the order they are read.
    pub(super) own: Vec<(PathBuf, SchemaPart)>,
    /// The folder a new file of the schema goes into.
    pub(super) folder: PathBuf,
    /// The files adopting has written so far.
    pub(super) left: Vec<Left>,
}

/// Returns whether a part takes anything away, which acts on the parts read before it.
fn takes_away(part: &SchemaPart) -> bool {
    !(part.retract.is_empty() && part.unset.is_empty())
}

impl Common<'_> {
    /// Finds common's file that holds one package and nothing else: what an earlier adoption
    /// left for it.
    fn home(&self, package: Option<&str>) -> Option<usize> {
        let only_this = |(_, part): &(PathBuf, SchemaPart)| {
            let alone = fold_parts(self.target, self.package, vec![part.clone()]);
            matches!(alone.as_slice(), [one] if one.package.as_deref() == package)
                && !takes_away(part)
        };
        self.own.iter().position(only_this)
    }

    /// Returns the path of a new file for a package.
    fn new_file(&self, package: Option<&str>) -> PathBuf {
        let id = &self.target.id;
        let name = match package {
            Some(package) => format!("{id}-{}.schema.yaml", fit(package)),
            None => format!("{id}.schema.yaml"),
        };
        let taken: Vec<&Path> = self.left.iter().map(|left| left.path.as_path()).collect();
        super::free_of(&self.folder, &name, &taken)
    }

    /// Adds one compacted part of the schema to common's files.
    pub(super) fn adopt(&mut self, package: Option<&str>, part: SchemaPart) {
        let home = self.home(package).filter(|_| !takes_away(&part));
        let Some(home) = home else {
            let path = self.new_file(package);
            self.left.push(Left {
                path,
                part,
                merged: false,
            });
            return;
        };
        let (path, held) = self.own[home].clone();
        let mut folded = fold_parts(self.target, self.package, vec![held, part]).into_iter();
        if let Some(Folded { part, .. }) = folded.next() {
            self.own[home].1 = part.clone();
            self.left.push(Left {
                path,
                part,
                merged: true,
            });
        }
        // What could not be said in the one file is read after it, in files of its own.
        for Folded { package, part } in folded {
            let path = self.new_file(package.as_deref());
            self.left.push(Left {
                path,
                part,
                merged: false,
            });
        }
    }
}

/// Reads common's own files of a schema that lie in the project. One that cannot be read as
/// YAML is left out: it is not one the bench adds to.
pub(super) fn own(files: &[PathBuf], project: &Path) -> Vec<(PathBuf, SchemaPart)> {
    let within = files.iter().filter(|file| super::lies_in(file, project));
    let read = |path: &PathBuf| Some((path.clone(), kernel::read_schema(path).ok()?));
    within.filter_map(read).collect()
}
