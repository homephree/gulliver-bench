//! Compacting a model: the difference between what lies beneath the files and what they make of
//! it, written down as the fewest parts that say it, one for each package.
//!
//! Nothing is worked out from the files being replaced. Gulliver reads the model without them and
//! with them, and what each of the model's own elements says in the two readings is set side by
//! side. What only the later reading says is declared; what only the earlier one says is taken
//! away with `retract`, `unset` and `unlink`. So an element added and then removed leaves
//! nothing, and a property set several times leaves its last value.

use crate::Error;
use crate::change::{gathered, parts_of};
use crate::kernel::{self, ElementPart, Kernel, LinkPart, ModelPart, UnsetPart, short};
use crate::library::Target;
use crate::proof::{Statement, TYPE, Term, statements};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

/// The package of each class.
const PACKAGES: &str = "SELECT ?class ?package WHERE { ?class gul:package ?package }";

/// What one element says: each property, by its id in full, with a value.
type Says = BTreeSet<(String, Term)>;

/// What every element of a model says in one reading, by the element's id as the model writes it.
type Reading = BTreeMap<String, Says>;

/// Returns a name without the label before it: `Service` of `phase:Service`.
pub(crate) fn bare(written: &str) -> &str {
    written.rsplit(':').next().unwrap_or(written)
}

/// How a model's own files write the names of things: what a part written for it must write too.
#[derive(Default)]
struct Written {
    /// What every id of the model's own begins with.
    namespace: String,
    /// The classes each of the model's own elements is declared with, by the element's id.
    types: HashMap<String, Vec<String>>,
    /// Each property and link, by its bare name.
    properties: HashMap<String, String>,
    /// Each class, by its bare name.
    classes: HashMap<String, String>,
    /// Each element of another model that a link names, by its bare id: `base:ward-21`.
    others: HashMap<String, String>,
}

impl Written {
    /// Reads how the files of a model write names.
    fn of(parts: &[ModelPart]) -> Written {
        let mut written = Written::default();
        let name = |written: &str, names: &mut HashMap<String, String>| {
            names.insert(bare(written).to_string(), written.to_string());
        };
        for part in parts {
            let ends = part.links.iter().chain(&part.unlink);
            for link in ends {
                name(&link.property, &mut written.properties);
                for end in [&link.source, &link.target] {
                    if end.contains(':') {
                        name(end, &mut written.others);
                    }
                }
            }
            for unset in &part.unset {
                name(&unset.property, &mut written.properties);
            }
            for element in &part.elements {
                let keys = element.properties.keys().chain(element.references.keys());
                for key in keys {
                    name(key, &mut written.properties);
                }
                for class in &element.types {
                    name(class, &mut written.classes);
                }
                let reached = element.references.values().flatten();
                for end in reached.filter(|end| end.contains(':')) {
                    name(end, &mut written.others);
                }
                written
                    .types
                    .insert(element.id.clone(), element.types.clone());
            }
        }
        written
    }

    /// Finds what the model's own ids begin with, from the things a reading names: the beginning
    /// that most of the things with a declared id share.
    fn find_namespace<'a>(&mut self, statements: impl Iterator<Item = &'a Statement>) {
        let mut times: BTreeMap<&str, usize> = BTreeMap::new();
        for statement in statements.filter(|statement| statement.property == TYPE) {
            if let Term::Thing(id) = &statement.subject
                && self.types.contains_key(short(id))
            {
                *times.entry(&id[..id.len() - short(id).len()]).or_default() += 1;
            }
        }
        let most = times.into_iter().max_by_key(|(_, times)| *times);
        self.namespace = most
            .map(|(namespace, _)| namespace.to_string())
            .unwrap_or_default();
    }

    /// Returns the id one of the model's own elements is written with. `None` for anything else.
    fn own<'a>(&self, id: &'a str) -> Option<&'a str> {
        let own = id.strip_prefix(&self.namespace)?;
        (!self.namespace.is_empty() && self.types.contains_key(own)).then_some(own)
    }

    /// Returns a property's or a link's name as the model's files write it.
    fn property(&self, id: &str) -> String {
        let name = short(id);
        self.properties
            .get(name)
            .cloned()
            .unwrap_or(name.to_string())
    }

    /// Returns a class's name as the model's files write it.
    fn class(&self, id: &str) -> String {
        let name = short(id);
        self.classes.get(name).cloned().unwrap_or(name.to_string())
    }

    /// Returns the end of a link as the model's files write it: one of its own elements by its
    /// id, another model's as `label:id`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] for an element of another model that none of the files names, so that
    /// its label is not known.
    fn end(&self, id: &str) -> Result<String, Error> {
        if let Some(own) = self.own(id) {
            return Ok(own.to_string());
        }
        self.others.get(short(id)).cloned().ok_or_else(|| {
            Error::Invalid(format!(
                "a link reaches `{id}`, which is not this model's own, and none of the model's \
                 files says under what label it is written."
            ))
        })
    }
}

/// Gathers what each of a model's own elements says in one reading.
fn reading(statements: &[Statement], written: &Written) -> Reading {
    let mut reading = Reading::new();
    for statement in statements {
        if let Term::Thing(id) = &statement.subject
            && let Some(own) = written.own(id)
        {
            let says = reading.entry(own.to_string()).or_default();
            says.insert((statement.property.clone(), statement.value.clone()));
        }
    }
    reading
}

/// Returns the class one statement says an element is of, by its id in full, if that is what
/// the statement says.
fn class_said((property, value): &(String, Term)) -> Option<&str> {
    match value {
        Term::Thing(class) if property == TYPE => Some(class.as_str()),
        _ => None,
    }
}

/// Returns the classes an element is of, in one reading, by their ids in full.
fn classes(says: &Says) -> Vec<&str> {
    says.iter().filter_map(class_said).collect()
}

/// The parts that say a model's difference, one for each package, as they are being written.
struct Parts<'a> {
    written: &'a Written,
    /// The package of each class, by the class's id in full.
    package: HashMap<String, String>,
    /// A part that says nothing yet, with the model's id and what it is written against.
    blank: ModelPart,
    /// The part for each package; the one with no package is for things whose class has none.
    of: BTreeMap<Option<String>, ModelPart>,
}

impl Parts<'_> {
    /// Returns the part an element's changes go into: that of its class's package.
    fn part(&mut self, says: &Says) -> &mut ModelPart {
        let packaged = |class: &&str| self.package.get(*class).cloned();
        let package = classes(says).iter().find_map(packaged);
        self.of.entry(package).or_insert_with(|| self.blank.clone())
    }

    /// Declares an element with everything a reading says of it.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when it says something a model's file cannot: a link to another model's
    /// element under no known label, or a value that is a thing with no id.
    fn declared(&self, id: &str, says: &Says) -> Result<ElementPart, Error> {
        let mut element = self.again(id, says);
        for (property, value) in says.iter().filter(|(property, _)| property != TYPE) {
            let name = self.written.property(property);
            match value {
                Term::Thing(to) => {
                    let to = self.written.end(to)?;
                    element.references.entry(name).or_default().push(to);
                }
                Term::Value { text, .. } => {
                    element
                        .properties
                        .entry(name)
                        .or_default()
                        .push(text.clone());
                }
                Term::Nameless(_) => {
                    return Err(Error::Invalid(format!(
                        "`{id}` has a value for `{name}` that is a thing with no id, which a \
                         model's file cannot write."
                    )));
                }
            }
        }
        Ok(element)
    }

    /// Declares an element again with nothing new said of it: what a later part adds to. Its
    /// classes are written in the order the model's files gave them, the first being the one
    /// its bare property names belong to.
    fn again(&self, id: &str, says: &Says) -> ElementPart {
        let now: Vec<String> = classes(says)
            .iter()
            .map(|class| self.written.class(class))
            .collect();
        let given = self.written.types.get(id).cloned().unwrap_or_default();
        let same = given.len() == now.len() && given.iter().all(|class| now.contains(class));
        ElementPart {
            id: id.to_string(),
            types: if same { given } else { now },
            properties: BTreeMap::new(),
            references: BTreeMap::new(),
        }
    }

    /// Writes down an element only the later reading has.
    fn added(&mut self, id: &str, now: &Says) -> Result<(), Error> {
        let element = self.declared(id, now)?;
        self.part(now).elements.push(element);
        Ok(())
    }

    /// Writes down an element only the earlier reading has.
    fn removed(&mut self, id: &str, was: &Says) {
        self.part(was).retract.push(id.to_string());
    }

    /// Writes down how an element both readings have differs. One whose class changed is taken
    /// away and declared again, whole.
    fn changed(&mut self, id: &str, was: &Says, now: &Says) -> Result<(), Error> {
        if classes(was) != classes(now) {
            self.removed(id, was);
            return self.added(id, now);
        }
        let (gone, new): (Vec<_>, Vec<_>) =
            (was.difference(now).collect(), now.difference(was).collect());
        let mut element = self.again(id, now);
        let mut links = Vec::new();
        for (property, value) in new {
            let name = self.written.property(property);
            match value {
                Term::Thing(to) => links.push(self.link(id, name, to)?),
                Term::Value { text, .. } => {
                    element
                        .properties
                        .entry(name)
                        .or_default()
                        .push(text.clone());
                }
                Term::Nameless(_) => {}
            }
        }
        let unlinked = gone.iter().filter_map(|(property, value)| match value {
            Term::Thing(to) => Some(self.link(id, self.written.property(property), to)),
            _ => None,
        });
        let unlinked: Vec<LinkPart> = unlinked.collect::<Result<_, _>>()?;
        let unset = self.unset(id, was, now);
        let part = self.part(now);
        part.unset.extend(unset);
        part.unlink.extend(unlinked);
        part.links.extend(links);
        if !element.properties.is_empty() {
            part.elements.push(element);
        }
        Ok(())
    }

    /// Makes a link's entry, as `links` and `unlink` write one.
    fn link(&self, source: &str, property: String, to: &str) -> Result<LinkPart, Error> {
        Ok(LinkPart {
            source: source.to_string(),
            property,
            target: self.written.end(to)?,
        })
    }

    /// Lists the values an element no longer has: a property's every value at once when none of
    /// them stays, and otherwise each one that went.
    fn unset(&self, id: &str, was: &Says, now: &Says) -> Vec<UnsetPart> {
        let values = |says: &Says, of: &str| -> BTreeSet<String> {
            let held = says.iter().filter(|(property, _)| property == of);
            held.filter_map(|(_, value)| match value {
                Term::Value { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
        };
        let properties: BTreeSet<&String> = was.iter().map(|(property, _)| property).collect();
        let mut unset = Vec::new();
        for property in properties {
            let (before, after) = (values(was, property), values(now, property));
            let gone: Vec<&String> = before.difference(&after).collect();
            let entry = |value: Option<String>| UnsetPart {
                id: id.to_string(),
                property: self.written.property(property),
                value,
            };
            if gone.len() == before.len() && !gone.is_empty() {
                unset.push(entry(None));
            } else {
                unset.extend(gone.into_iter().map(|value| entry(Some(value.clone()))));
            }
        }
        unset
    }
}

/// Returns whether a part of a model says anything.
fn says_something(part: &ModelPart) -> bool {
    !(part.elements.is_empty()
        && part.relationships.is_empty()
        && part.links.is_empty()
        && part.retract.is_empty()
        && part.unset.is_empty()
        && part.unlink.is_empty()
        && part.restore.is_empty())
}

/// Reads the package of each class a model's elements may be of.
fn packages(kernel: &mut Kernel, target: &Target) -> HashMap<String, String> {
    let rows = kernel.select(target, PACKAGES).map(|table| table.rows);
    let pair = |row: Vec<Option<String>>| {
        let mut cells = row.into_iter().flatten();
        Some((cells.next()?, cells.next()?))
    };
    rows.unwrap_or_default()
        .into_iter()
        .filter_map(pair)
        .collect()
}

/// Reads the package of each class a model's elements may be of, by the class's name.
pub(crate) fn element_packages(kernel: &mut Kernel, target: &Target) -> HashMap<String, String> {
    let named = |(class, package): (String, String)| (short(&class).to_string(), package);
    packages(kernel, target).into_iter().map(named).collect()
}

/// Writes the difference `files` make to a model as the fewest parts that say it: one for each
/// package, with the package's name. `beneath` reads the library without the files, and `whole`
/// with them.
///
/// # Errors
///
/// [`Error::Invalid`] when the difference holds something a model's file cannot say, and
/// [`Error::Project`] when Gulliver cannot read the model.
pub(super) fn difference(
    beneath: &mut Kernel,
    whole: &mut Kernel,
    target: &Target,
    files: &[PathBuf],
) -> Result<Vec<(Option<String>, ModelPart)>, Error> {
    let parts = parts_of(whole, target, kernel::read_model)?;
    let mut written = Written::of(&parts);
    // A model the files themselves begin says nothing beneath them.
    let before = statements(beneath, target).unwrap_or_default();
    let after = statements(whole, target)?;
    written.find_namespace(before.iter().chain(&after));
    let (was, now) = (reading(&before, &written), reading(&after, &written));

    let mut package = packages(beneath, target);
    package.extend(packages(whole, target));
    let mut blank = kernel::model_part(
        &target.id,
        gathered(parts.iter().map(|part| &part.schemas)),
        gathered(parts.iter().map(|part| &part.imports)),
    );
    let replaced: Vec<ModelPart> = files
        .iter()
        .map(|file| kernel::read_model(file))
        .collect::<Result<_, _>>()?;
    let notes = replaced.iter().map(|part| &part.log);
    let mut compacting = Parts {
        written: &written,
        package,
        of: BTreeMap::new(),
        blank: blank.clone(),
    };
    let ids: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    for id in ids {
        match (was.get(id), now.get(id)) {
            (None, Some(now)) => compacting.added(id, now)?,
            (Some(was), None) => compacting.removed(id, was),
            (Some(was), Some(now)) if was != now => compacting.changed(id, was, now)?,
            _ => {}
        }
    }
    // What the files noted of how they came about is kept, with the first part.
    blank.log = gathered(notes);
    let mut said: Vec<(Option<String>, ModelPart)> = compacting
        .of
        .into_iter()
        .filter(|(_, part)| says_something(part))
        .collect();
    if let Some((_, first)) = said.first_mut() {
        first.log = blank.log;
    }
    Ok(said)
}
