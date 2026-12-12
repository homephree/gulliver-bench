//! Compacting a schema: the files' declarations folded together, one part for each package.
//!
//! The bench only adds to a schema, and Gulliver merges the parts of one: a class declared again
//! gains what the later part says, and a property declared again is replaced. So the fold is the
//! same merge, done on the files: every declaration of a class becomes one, and the last
//! declaration of a property is the one kept.
//!
//! Two things cannot be said twice in one part: a class's description (Gulliver keeps every one
//! a schema's parts give) and what a part takes away, which acts on the parts before it. Where
//! the files say such a thing again, the fold begins a later part, read after the first. That is
//! the only time a package is given more than one.

use crate::Error;
use crate::kernel::{self, ClassPart, Kernel, LinkTypePart, ListPart, SchemaPart, short};
use crate::library::Target;
use crate::views;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// One part of a compacted schema.
pub(crate) struct Folded {
    /// The package whose classes it declares. The part with none holds link types, lists of
    /// allowed values, and classes in no package.
    pub(crate) package: Option<String>,
    /// The part.
    pub(crate) part: SchemaPart,
}

/// The parts read together: one for each package. A fold is a run of these, each read after the
/// one before.
type Together = BTreeMap<Option<String>, SchemaPart>;

/// Returns whether two things said once each say different things.
fn differ<T: PartialEq>(one: &Option<T>, other: &Option<T>) -> bool {
    matches!((one, other), (Some(one), Some(other)) if one != other)
}

/// Adds to a list what it does not hold already, in the order given.
fn add_new<T: PartialEq + Clone>(list: &mut Vec<T>, more: &[T]) {
    for entry in more {
        if !list.contains(entry) {
            list.push(entry.clone());
        }
    }
}

/// Puts a declaration among others of its kind: over the one of the same name, or after them.
fn replace_or_add<T: Clone>(list: &mut Vec<T>, entry: &T, name: fn(&T) -> &str) {
    match list.iter_mut().find(|held| name(held) == name(entry)) {
        Some(held) => *held = entry.clone(),
        None => list.push(entry.clone()),
    }
}

/// Returns whether a part of a schema says anything.
fn says_something(part: &SchemaPart) -> bool {
    !(part.classes.is_empty()
        && part.relationships.is_empty()
        && part.enums.is_empty()
        && part.retract.is_empty()
        && part.unset.is_empty())
}

/// A schema's files being folded.
struct Fold<'a> {
    /// A part that says nothing yet, with the schema's id and what it imports.
    blank: SchemaPart,
    /// The package each class is in, as the schema resolves, by the class's name.
    package: &'a HashMap<String, String>,
    /// The runs of parts made so far, the last being the one still added to.
    runs: Vec<Together>,
}

impl Fold<'_> {
    /// Returns the part of the last run that is for one package.
    fn part(&mut self, package: Option<String>) -> &mut SchemaPart {
        let blank = self.blank.clone();
        let last = self.runs.last_mut().expect("a fold begins with one run");
        last.entry(package).or_insert(blank)
    }

    /// Begins a run of parts read after those made so far.
    fn begin_again(&mut self) {
        self.runs.push(Together::new());
    }

    /// Folds in one file of the schema.
    fn add(&mut self, file: SchemaPart) {
        let takes_away = !(file.retract.is_empty() && file.unset.is_empty());
        if takes_away {
            // What a part takes away acts on every part before it, so it cannot join them.
            self.begin_again();
            let part = self.part(None);
            part.retract = file.retract.clone();
            part.unset = file.unset.clone();
        }
        for mut class in file.classes {
            class.package = class.package.or_else(|| file.package.clone());
            self.add_class(class);
        }
        for link in &file.relationships {
            self.add_link_type(link);
        }
        for list in &file.enums {
            self.add_list(list);
        }
    }

    /// Folds in one declaration of a class.
    fn add_class(&mut self, class: ClassPart) {
        let resolved = || self.package.get(&class.name).cloned();
        let package = class.package.clone().or_else(resolved);
        let said_otherwise = |held: &ClassPart| {
            held.name == class.name
                && (differ(&held.description, &class.description)
                    || differ(&held.package, &class.package))
        };
        if self
            .part(package.clone())
            .classes
            .iter()
            .any(said_otherwise)
        {
            self.begin_again();
        }
        let part = self.part(package);
        let Some(held) = part.classes.iter_mut().find(|held| held.name == class.name) else {
            part.classes.push(class);
            return;
        };
        add_new(&mut held.extends, &class.extends);
        held.r#abstract |= class.r#abstract;
        held.package = held.package.take().or(class.package);
        held.description = held.description.take().or(class.description);
        for property in &class.properties {
            replace_or_add(&mut held.properties, property, |property| &property.name);
        }
    }

    /// Folds in one declaration of a link type: its ends only widen.
    fn add_link_type(&mut self, link: &LinkTypePart) {
        let said_otherwise = |held: &LinkTypePart| {
            held.name == link.name && differ(&held.description, &link.description)
        };
        if self.part(None).relationships.iter().any(said_otherwise) {
            self.begin_again();
        }
        let part = self.part(None);
        let Some(held) = part
            .relationships
            .iter_mut()
            .find(|held| held.name == link.name)
        else {
            part.relationships.push(link.clone());
            return;
        };
        add_new(&mut held.source, &link.source);
        add_new(&mut held.target, &link.target);
        held.description = held.description.take().or(link.description.clone());
        for property in &link.properties {
            replace_or_add(&mut held.properties, property, |property| &property.name);
        }
    }

    /// Folds in one declaration of a list of allowed values: its values only grow.
    fn add_list(&mut self, list: &ListPart) {
        let said_otherwise = |held: &ListPart| {
            held.name == list.name && differ(&held.description, &list.description)
        };
        if self.part(None).enums.iter().any(said_otherwise) {
            self.begin_again();
        }
        let part = self.part(None);
        let Some(held) = part.enums.iter_mut().find(|held| held.name == list.name) else {
            part.enums.push(list.clone());
            return;
        };
        add_new(&mut held.values, &list.values);
        held.value_descriptions
            .extend(list.value_descriptions.clone());
        held.description = held.description.take().or(list.description.clone());
    }
}

/// Folds the files that change a schema into the fewest parts that say the same: one for each
/// package, in the order they are to be read. `whole` reads the library with the files.
///
/// # Errors
///
/// [`Error::Invalid`] for a file written in Turtle, and [`Error::Project`] when Gulliver cannot
/// read the schema or one of the files.
pub(super) fn folded(
    whole: &mut Kernel,
    target: &Target,
    files: &[PathBuf],
) -> Result<Vec<Folded>, Error> {
    let parts: Vec<SchemaPart> = files
        .iter()
        .map(|file| kernel::read_schema(file))
        .collect::<Result<_, _>>()?;
    let package = class_packages(whole, target)?;
    Ok(fold_parts(target, &package, parts))
}

/// Reads the package each class of a schema is in, as the schema resolves, by the class's name.
///
/// # Errors
///
/// [`Error::Project`] when Gulliver cannot read the schema.
pub(crate) fn class_packages(
    whole: &mut Kernel,
    target: &Target,
) -> Result<HashMap<String, String>, Error> {
    let resolved = views::whole(whole, target, "name")?.package;
    let named = |(class, package): (String, String)| (short(&class).to_string(), package);
    Ok(resolved.into_iter().map(named).collect())
}

/// Folds parts of one schema, in the order they are read, into the fewest that say the same:
/// one for each package, and a later one only where something is said a second time that a part
/// can say once.
pub(crate) fn fold_parts(
    target: &Target,
    package: &HashMap<String, String>,
    parts: Vec<SchemaPart>,
) -> Vec<Folded> {
    let imports = parts.iter().map(|part| &part.imports);
    let mut fold = Fold {
        blank: kernel::schema_part(&target.id, crate::change::gathered(imports)),
        package,
        runs: vec![Together::new()],
    };
    for part in parts {
        fold.add(part);
    }
    let said = fold.runs.into_iter().flatten();
    let folded = |(package, part): (Option<String>, SchemaPart)| Folded { package, part };
    said.filter(|(_, part)| says_something(part))
        .map(folded)
        .collect()
}
