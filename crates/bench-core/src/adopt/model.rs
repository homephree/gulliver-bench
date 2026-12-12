//! Adopting a model: common's own files made to say what the variant says.
//!
//! A compacted part of a model is a difference: elements declared, and what is taken away with
//! `retract`, `unset` and `unlink`. Common's own files take nothing away from themselves. So the
//! difference is not added to them: it is carried out on them. An element retracted is removed
//! from the file that declares it, a value unset is removed from its element, and what is
//! declared is added to the element where it lies, or to the file of its package.
//!
//! Only the files the difference touches are written again.

use crate::Error;
use crate::compact::{bare, fit};
use crate::kernel::{self, ElementPart, LinkPart, ModelPart, UnsetPart};
use crate::library::Target;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// One of common's own files of a model.
pub(super) struct Own {
    /// Where it is.
    pub(super) path: PathBuf,
    /// What it says.
    pub(super) part: ModelPart,
    /// Whether adopting has changed what it says, or begun it.
    pub(super) state: State,
}

/// What adopting has done to one of common's files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    /// Nothing: it is as common has it.
    Untouched,
    /// What it says has changed.
    Changed,
    /// It is a new file.
    New,
}

/// Common's own files of one model, as adopting changes them.
pub(super) struct Common<'a> {
    /// The model.
    pub(super) target: &'a Target,
    /// Its files that lie in the project, in the order they are read.
    pub(super) own: Vec<Own>,
    /// The package of each class, by the class's name.
    pub(super) package: &'a HashMap<String, String>,
    /// The folder a new file of the model goes into.
    pub(super) folder: PathBuf,
}

/// Where an element is declared: which file, and which of its elements.
type Place = (usize, usize);

/// Returns the key a map has for a name, however either is labelled: `phase:serves` for
/// `serves`.
fn key_for<V>(map: &BTreeMap<String, V>, name: &str) -> String {
    let same = |key: &&String| bare(key) == bare(name);
    map.keys().find(same).cloned().unwrap_or(name.to_string())
}

/// Adds values to those a property has, leaving out any it has already.
fn add_values(held: &mut BTreeMap<String, Vec<String>>, name: &str, values: &[String]) {
    let held = held.entry(key_for(held, name)).or_default();
    for value in values {
        if !held.contains(value) {
            held.push(value.clone());
        }
    }
}

/// Takes one value from those a property has, or all of them, and the property with its last.
fn take_values(held: &mut BTreeMap<String, Vec<String>>, name: &str, value: Option<&str>) -> bool {
    let key = key_for(held, name);
    let Some(values) = held.get_mut(&key) else {
        return false;
    };
    let before = values.len();
    values.retain(|held| value.is_some_and(|value| held != value));
    let taken = values.len() < before;
    if values.is_empty() {
        held.remove(&key);
    }
    taken
}

impl Common<'_> {
    /// Says that something a variant changes is not in common's own files in the project, so
    /// that the bench has nowhere to change it.
    fn not_ours(&self, what: &str) -> Error {
        Error::Invalid(format!(
            "`{what}` is not in a file of `{}` that lies in the project, so adopting cannot \
             change it there. Common's files outside the project are not written.",
            self.target.id
        ))
    }

    /// Finds where an element is declared.
    fn place(&self, id: &str) -> Option<Place> {
        let files = self.own.iter().enumerate();
        let mut places = files.filter_map(|(file, own)| {
            let at = own.part.elements.iter().position(|held| held.id == id)?;
            Some((file, at))
        });
        places.next()
    }

    /// Marks one of common's files as changed, unless it is a new one.
    fn touch(&mut self, file: usize) {
        if self.own[file].state == State::Untouched {
            self.own[file].state = State::Changed;
        }
    }

    /// Returns an element to change, and marks its file as changed.
    fn element(&mut self, id: &str) -> Result<&mut ElementPart, Error> {
        let (file, at) = self.place(id).ok_or_else(|| self.not_ours(id))?;
        self.touch(file);
        Ok(&mut self.own[file].part.elements[at])
    }

    /// Removes an element, with the links its file's `links` list gives it.
    fn retract(&mut self, id: &str) -> Result<(), Error> {
        let (file, at) = self.place(id).ok_or_else(|| self.not_ours(id))?;
        self.own[file].part.elements.remove(at);
        self.touch(file);
        for file in 0..self.own.len() {
            let links = &mut self.own[file].part.links;
            let before = links.len();
            links.retain(|link| link.source != id);
            if links.len() < before {
                self.touch(file);
            }
        }
        Ok(())
    }

    /// Takes a value, or every value, of a property from an element.
    fn unset(&mut self, unset: &UnsetPart) -> Result<(), Error> {
        let said = format!("{}.{}", unset.id, unset.property);
        let element = self.element(&unset.id)?;
        let taken = take_values(
            &mut element.properties,
            &unset.property,
            unset.value.as_deref(),
        );
        taken.then_some(()).ok_or_else(|| self.not_ours(&said))
    }

    /// Takes a link away: from the element that declares it, or from a file's `links` list.
    fn unlink(&mut self, link: &LinkPart) -> Result<(), Error> {
        if let Some((file, at)) = self.place(&link.source) {
            let references = &mut self.own[file].part.elements[at].references;
            if take_values(references, &link.property, Some(&link.target)) {
                self.touch(file);
                return Ok(());
            }
        }
        let same = |held: &LinkPart| {
            held.source == link.source
                && bare(&held.property) == bare(&link.property)
                && held.target == link.target
        };
        for file in 0..self.own.len() {
            let links = &mut self.own[file].part.links;
            if let Some(at) = links.iter().position(same) {
                links.remove(at);
                self.touch(file);
                return Ok(());
            }
        }
        let said = format!("{} {} {}", link.source, link.property, link.target);
        Err(self.not_ours(&said))
    }

    /// Declares an element: adds what is said to the element where common has it, or adds the
    /// element to the file of its package.
    fn declare(&mut self, element: &ElementPart, schemas: &ModelPart) -> Result<(), Error> {
        if self.place(&element.id).is_none() {
            self.home(element, schemas)
                .part
                .elements
                .push(element.clone());
            return Ok(());
        }
        let held = self.element(&element.id)?;
        for (name, values) in &element.properties {
            add_values(&mut held.properties, name, values);
        }
        for (name, ends) in &element.references {
            add_values(&mut held.references, name, ends);
        }
        Ok(())
    }

    /// Returns the package an element is in: its class's.
    fn package_of(&self, element: &ElementPart) -> Option<&String> {
        let class = element.types.first()?;
        self.package.get(bare(class))
    }

    /// Returns the file a new element goes into: common's own file that holds the most
    /// elements of its package, or a new file for the package where none holds any.
    fn home(&mut self, element: &ElementPart, schemas: &ModelPart) -> &mut Own {
        let package = self.package_of(element).cloned();
        let of_package = |own: &Own| {
            let same = |held: &&ElementPart| self.package_of(held) == package.as_ref();
            own.part.elements.iter().filter(same).count()
        };
        let counted = self.own.iter().map(of_package).enumerate();
        let most = counted
            .filter(|(_, held)| *held > 0)
            .max_by_key(|(_, held)| *held);
        let at = match most {
            Some((at, _)) => at,
            None => {
                self.own.push(self.begun(package.as_deref(), schemas));
                self.own.len() - 1
            }
        };
        self.touch(at);
        &mut self.own[at]
    }

    /// Begins a file for a package common has no file for.
    fn begun(&self, package: Option<&str>, schemas: &ModelPart) -> Own {
        let id = &self.target.id;
        let name = match package {
            Some(package) => format!("{id}-{}.model.yaml", fit(package)),
            None => format!("{id}.model.yaml"),
        };
        Own {
            path: super::free(&self.folder, &name),
            part: kernel::model_part(id, schemas.schemas.clone(), schemas.imports.clone()),
            state: State::New,
        }
    }

    /// Carries out one compacted part of the model on common's files.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when the part changes what is not in a file of common's in the
    /// project, or says something the bench does not write.
    pub(super) fn adopt(&mut self, part: &ModelPart) -> Result<(), Error> {
        if !(part.relationships.is_empty() && part.restore.is_empty()) {
            return Err(Error::Invalid(format!(
                "the variant's changes to `{}` hold what the bench does not write: a link with \
                 an id of its own, or something put back from an imported model.",
                self.target.id
            )));
        }
        for id in &part.retract {
            self.retract(id)?;
        }
        for unset in &part.unset {
            self.unset(unset)?;
        }
        for link in &part.unlink {
            self.unlink(link)?;
        }
        for element in &part.elements {
            self.declare(element, part)?;
        }
        for link in &part.links {
            let held = self.element(&link.source)?;
            add_values(
                &mut held.references,
                &link.property,
                std::slice::from_ref(&link.target),
            );
        }
        Ok(())
    }
}

/// Reads common's own files of a model that lie in the project.
///
/// # Errors
///
/// [`Error::Project`] when one cannot be read, and [`Error::Invalid`] for one written in Turtle.
pub(super) fn own(files: &[PathBuf], project: &Path) -> Result<Vec<Own>, Error> {
    let within = files.iter().filter(|file| super::lies_in(file, project));
    let read = |path: &PathBuf| {
        Ok(Own {
            path: path.clone(),
            part: kernel::read_model(path)?,
            state: State::Untouched,
        })
    };
    within.map(read).collect()
}
