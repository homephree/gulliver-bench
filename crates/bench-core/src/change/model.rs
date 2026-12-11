//! The operations on a model, each written as a part of the model: what it adds is declared, and
//! what it takes away is said with Gulliver's `retract`, `unset` and `unlink`.

use super::{Operation, gathered, parts_of, yaml};
use crate::Error;
use crate::kernel::{self, ElementPart, Kernel, LinkPart, ModelPart, Reading, UnsetPart};
use crate::library::Target;
use crate::project::Project;
use crate::thing::{self, ThingDetails};
use crate::variant::Variant;
use std::collections::BTreeMap;

/// A model as its files write it, with Gulliver's reading of it to ask about.
struct Model<'a> {
    project: &'a Project,
    kernel: &'a mut Kernel,
    target: &'a Target,
    /// Every file of the model, in the order Gulliver reads them.
    parts: Vec<ModelPart>,
}

impl Model<'_> {
    /// Returns a part of the model that says nothing yet, with the labels the model's files write
    /// classes and imported elements with.
    fn blank(&self) -> ModelPart {
        kernel::model_part(
            &self.target.id,
            gathered(self.parts.iter().map(|part| &part.schemas)),
            gathered(self.parts.iter().map(|part| &part.imports)),
        )
    }

    /// Returns the classes an element is declared with, if one of the model's own files declares
    /// it.
    fn types(&self, id: &str) -> Option<Vec<String>> {
        let mut declared = self.parts.iter().flat_map(|part| &part.elements);
        declared
            .find(|element| element.id == id)
            .map(|element| element.types.clone())
    }

    /// Finds one of the model's own elements, however the person named it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such element, and [`Error::Invalid`] when it comes
    /// from a model this one imports.
    fn own(&mut self, said: &str) -> Result<(String, ThingDetails), Error> {
        let ask = thing::Ask {
            target: self.target.clone(),
            variant: Variant::Common,
            against: None,
            id: said.to_string(),
        };
        let details = thing::thing(self.project, self.kernel, &ask)?;
        if self.types(&details.short).is_none() {
            return Err(Error::Invalid(format!(
                "`{}` is not `{}`'s own: it comes from a model this one imports. Open that model \
                 to change it.",
                details.short, self.target.id
            )));
        }
        Ok((details.short.clone(), details))
    }

    /// Returns an end of a link as the model writes it: one of its own elements by id, or an
    /// imported one as `label:id`, which is passed on as it is written.
    fn end(&mut self, said: &str) -> Result<String, Error> {
        let labelled = said.contains(':') && !said.contains('/');
        if labelled {
            return Ok(said.to_string());
        }
        self.own(said).map(|(id, _)| id)
    }

    /// Returns whether an element of the model already links to a thing by a property. An end
    /// that is not the model's own is not looked into, and counts as not linked.
    fn is_linked(&mut self, source: &str, property: &str, target: &str) -> bool {
        let Ok((_, now)) = self.own(source) else {
            return false;
        };
        let same =
            |link: &thing::Linked| link.name == last(property) && last(&link.id) == last(target);
        now.out.iter().any(same)
    }

    /// Returns the id of a linked thing as this model writes it, when it is the model's own.
    fn own_id(&self, iri: &str) -> Option<String> {
        let id = kernel::short(iri);
        self.types(id).map(|_| id.to_string())
    }

    /// Declares an element again, as it is in what Gulliver now reads: its values and its links
    /// out, with the links to it.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when a link goes to or comes from an element of an imported model, which
    /// the bench cannot write back.
    fn declared_again(
        &self,
        id: &str,
        stood: &ThingDetails,
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        let foreign = |other: &str| {
            Error::Invalid(format!(
                "`{id}` had a link with `{other}`, which is another model's. Put it back by \
                 writing the file by hand, or by undoing the change that removed it."
            ))
        };
        let mut element = ElementPart {
            id: id.to_string(),
            types: self.types(id).unwrap_or_default(),
            properties: BTreeMap::new(),
            references: BTreeMap::new(),
        };
        for property in &stood.properties {
            let values = element.properties.entry(property.name.clone()).or_default();
            values.push(property.value.clone());
        }
        for link in &stood.out {
            let to = self.own_id(&link.id).ok_or_else(|| foreign(&link.label))?;
            element
                .references
                .entry(link.name.clone())
                .or_default()
                .push(to);
        }
        for link in &stood.into {
            part.links.push(LinkPart {
                source: self.own_id(&link.id).ok_or_else(|| foreign(&link.label))?,
                property: link.name.clone(),
                target: id.to_string(),
            });
        }
        part.elements.push(element);
        Ok(())
    }

    /// Puts back an element that the model's files removed: reads the library without the files
    /// that removed it, and declares the element again as it stood there.
    fn put_back(&mut self, id: &str, part: &mut ModelPart) -> Result<(), Error> {
        let files = self.kernel.parts(self.target)?;
        let removes = |held: &&ModelPart| held.retract.iter().any(|removed| removed == id);
        let removing: Vec<_> = files
            .iter()
            .zip(&self.parts)
            .filter(|(_, held)| removes(held))
            .map(|(file, _)| file.clone())
            .collect();
        if self.types(id).is_none() || removing.is_empty() {
            return Err(Error::Invalid(format!(
                "`{id}` has not been removed from `{}`, so there is nothing to put back. Give \
                 the id as the model wrote it.",
                self.target.id
            )));
        }
        let kept = self.kernel.files().into_iter();
        let without = Reading {
            instead: kept
                .filter(|file| !removing.contains(file))
                .map(|file| file.display().to_string())
                .collect(),
            after: Vec::new(),
        };
        let mut before = Kernel::open(self.kernel.directory(), without)?;
        let ask = thing::Ask {
            target: self.target.clone(),
            variant: Variant::Common,
            against: None,
            id: id.to_string(),
        };
        let stood = thing::thing(self.project, &mut before, &ask)?;
        self.declared_again(id, &stood, part)
    }

    /// Writes an operation into a part of the model.
    fn apply(&mut self, operation: &Operation, part: &mut ModelPart) -> Result<(), Error> {
        match operation {
            Operation::AddElement {
                id,
                class,
                properties,
            } => {
                if self.types(id).is_some() {
                    return Err(Error::Invalid(format!(
                        "`{}` already has an element with the id `{id}`.",
                        self.target.id
                    )));
                }
                let fits = id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                    && id.chars().next().is_some_and(|c| c != '-');
                if !fits {
                    return Err(Error::Invalid(format!(
                        "`{id}` cannot be an element's id: an id is letters, digits, `-` and \
                         `_`, and does not begin with `-`."
                    )));
                }
                part.elements.push(ElementPart {
                    id: id.clone(),
                    types: vec![class.clone()],
                    properties: properties.clone(),
                    references: BTreeMap::new(),
                });
            }
            Operation::SetProperty {
                id,
                property,
                values,
            } => {
                if values.is_empty() {
                    return Err(Error::Invalid(format!(
                        "`set-property` needs at least one value. `take-value` takes every value \
                         of `{property}` away."
                    )));
                }
                let (id, now) = self.own(id)?;
                if said(&now, property) == sorted(values) {
                    return Err(Error::Invalid(format!(
                        "`{id}` already says that for `{property}`."
                    )));
                }
                if has(&now, property) {
                    part.unset.push(UnsetPart {
                        id: id.clone(),
                        property: property.clone(),
                        value: None,
                    });
                }
                part.elements.push(ElementPart {
                    types: self.types(&id).unwrap_or_default(),
                    id,
                    properties: BTreeMap::from([(property.clone(), values.clone())]),
                    references: BTreeMap::new(),
                });
            }
            Operation::TakeValue {
                id,
                property,
                value,
            } => {
                let (id, now) = self.own(id)?;
                if !has(&now, property) {
                    return Err(Error::Invalid(format!(
                        "`{id}` has no value for `{property}` to take away."
                    )));
                }
                part.unset.push(UnsetPart {
                    id,
                    property: property.clone(),
                    value: value.clone(),
                });
            }
            Operation::Link {
                source,
                property,
                target,
            } => {
                if self.is_linked(source, property, target) {
                    return Err(Error::Invalid(format!(
                        "`{source}` is already linked to `{target}` by `{property}`."
                    )));
                }
                part.links.push(LinkPart {
                    source: self.end(source)?,
                    property: property.clone(),
                    target: self.end(target)?,
                });
            }
            Operation::Unlink {
                source,
                property,
                target,
            } => {
                let (source, target) = (self.end(source)?, self.end(target)?);
                if !self.is_linked(&source, property, &target) {
                    return Err(Error::Invalid(format!(
                        "`{source}` has no link to `{target}` by `{property}` to take away."
                    )));
                }
                part.unlink.push(LinkPart {
                    source,
                    property: property.clone(),
                    target,
                });
            }
            Operation::RemoveElement { id } => {
                let (id, now) = self.own(id)?;
                for link in &now.into {
                    if let Some(source) = self.own_id(&link.id) {
                        part.unlink.push(LinkPart {
                            source,
                            property: link.name.clone(),
                            target: id.clone(),
                        });
                    }
                }
                part.retract.push(id);
            }
            Operation::PutBack { id } => self.put_back(id, part)?,
            _ => unreachable!("`change` gives a model only a model's operations"),
        }
        Ok(())
    }
}

/// Returns whether an element has a value for a property, named bare or as `label:name`.
/// Returns the last part of a name: what follows its prefix, or the last part of an id in full.
fn last(name: &str) -> &str {
    name.rsplit([':', '#', '/']).next().unwrap_or(name)
}

/// Returns values in an order that does not depend on how they were given.
fn sorted(values: &[String]) -> Vec<String> {
    let mut values = values.to_vec();
    values.sort();
    values
}

/// Returns the values an element has for a property, in order.
fn said(element: &ThingDetails, property: &str) -> Vec<String> {
    let held = element.properties.iter();
    let values: Vec<String> = held
        .filter(|held| held.name == last(property))
        .map(|held| held.value.clone())
        .collect();
    sorted(&values)
}

fn has(element: &ThingDetails, property: &str) -> bool {
    let name = property.rsplit(':').next().unwrap_or(property);
    element.properties.iter().any(|held| held.name == name)
}

/// Writes the part of a model that makes one change, as the YAML Gulliver reads.
///
/// # Errors
///
/// As the operations say: [`Error::NotFound`] and [`Error::Invalid`] for what is not there, not
/// the model's own, or not a change.
pub fn part(
    project: &Project,
    kernel: &mut Kernel,
    target: &Target,
    operation: &Operation,
) -> Result<String, Error> {
    let parts = parts_of(kernel, target, kernel::read_model)?;
    let mut model = Model {
        project,
        kernel,
        target,
        parts,
    };
    let mut part = model.blank();
    model.apply(operation, &mut part)?;
    yaml(&part)
}
