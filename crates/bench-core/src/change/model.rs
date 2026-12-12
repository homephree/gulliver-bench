//! The operations on a model, each written as a part of the model: what it adds is declared, and
//! what it takes away is said with Gulliver's `retract`, `unset` and `unlink`.

use super::{gathered, parts_of, yaml};
use crate::Error;
use crate::kernel::{self, ElementPart, Kernel, LinkPart, ModelPart, Reading, UnsetPart};
use crate::library::Target;
use crate::project::Project;
use crate::thing::{self, ThingDetails};
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::BTreeMap;
use strum::{IntoStaticStr, VariantNames};

/// One edit of a model. Its elements are named by id, by the last part of the id, or by name.
#[derive(Debug, Clone, Deserialize, JsonSchema, IntoStaticStr, VariantNames)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
#[strum(serialize_all = "kebab-case")]
pub enum ModelOperation {
    /// Model: adds an element.
    AddElement {
        /// The new element's id: letters, digits, `-` and `_`.
        id: String,
        /// The class it is of, as the model writes it: `Service`, or `label:Name`.
        class: String,
        /// Its properties: each name with its values.
        #[serde(default)]
        properties: BTreeMap<String, Vec<String>>,
    },
    /// Model: sets a property of an element to these values, in place of any it had.
    SetProperty {
        /// The element.
        id: String,
        /// The property's name.
        property: String,
        /// The values it is to have. At least one.
        values: Vec<String>,
    },
    /// Model: takes one value of a property away from an element, or every value.
    TakeValue {
        /// The element.
        id: String,
        /// The property's name.
        property: String,
        /// The value to take away. Without it, every value.
        value: Option<String>,
    },
    /// Model: links two elements.
    Link {
        /// The element the link leaves.
        source: String,
        /// The link's name: a property whose range is a class, or a link type.
        property: String,
        /// The element the link arrives at.
        target: String,
    },
    /// Model: takes a link between two elements away. Both elements stay.
    Unlink {
        /// The element the link leaves.
        source: String,
        /// The link's name.
        property: String,
        /// The element the link arrives at.
        target: String,
    },
    /// Model: removes an element, and the links to it.
    RemoveElement {
        /// The element.
        id: String,
    },
    /// Model: puts back an element that was removed, as it stood, with the links to it.
    PutBack {
        /// The element's id, as the model wrote it.
        id: String,
    },
    /// Model: makes an element one of another class. It keeps its id, its values and its links;
    /// the check says which of them the new class does not allow.
    ChangeClass {
        /// The element.
        id: String,
        /// The class it is to be of, as the model writes it: `Process`, or `label:Name`.
        class: String,
    },
    /// Model: gives an element another id. Its values and its links go with it, and a comparison
    /// shows one element whose id changed. `suggest-id` proposes an id.
    Rename {
        /// The element.
        id: String,
        /// The id it is to have: letters, digits, `-` and `_`.
        to: String,
    },
}

impl ModelOperation {
    /// Returns the element the operation is done to.
    pub(super) fn subject(&self) -> &str {
        match self {
            Self::AddElement { id, .. }
            | Self::SetProperty { id, .. }
            | Self::TakeValue { id, .. }
            | Self::RemoveElement { id }
            | Self::PutBack { id }
            | Self::ChangeClass { id, .. }
            | Self::Rename { id, .. } => id,
            Self::Link { source, .. } | Self::Unlink { source, .. } => source,
        }
    }

    /// Returns the element the operation brings into being, when it does.
    pub(super) fn adds(&self) -> Option<&str> {
        match self {
            Self::AddElement { id, .. } | Self::PutBack { id } | Self::Rename { to: id, .. } => {
                Some(id)
            }
            _ => None,
        }
    }

    /// Returns the id the operation gives an element that the model has not had.
    pub(super) fn new_id(&self) -> Option<&str> {
        match self {
            Self::AddElement { id, .. } | Self::Rename { to: id, .. } => Some(id),
            _ => None,
        }
    }

    /// Returns the id the operation gives an element in place of the one it had: the new id, then
    /// the old.
    pub(super) fn renames(&self) -> Option<(&str, &str)> {
        match self {
            Self::Rename { id, to } => Some((to, id)),
            _ => None,
        }
    }

    /// Returns the element the operation removes, when it removes one.
    pub(super) fn removes(&self) -> Option<&str> {
        match self {
            Self::RemoveElement { id } | Self::Rename { id, .. } => Some(id),
            _ => None,
        }
    }

    /// Says what the operation does, as a person would.
    pub(super) fn says(&self) -> String {
        match self {
            Self::AddElement { id, class, .. } => format!("adds the {class} `{id}`"),
            Self::SetProperty {
                id,
                property,
                values,
            } => format!("sets `{property}` of `{id}` to {}", quoted(values)),
            Self::TakeValue {
                id,
                property,
                value: Some(value),
            } => format!("takes \"{value}\" from `{property}` of `{id}`"),
            Self::TakeValue { id, property, .. } => {
                format!("takes every value of `{property}` from `{id}`")
            }
            Self::Link {
                source,
                property,
                target,
            } => format!("links `{source}` to `{target}` by `{property}`"),
            Self::Unlink {
                source,
                property,
                target,
            } => format!("takes away the link `{property}` from `{source}` to `{target}`"),
            Self::RemoveElement { id } => format!("removes `{id}`"),
            Self::PutBack { id } => format!("puts `{id}` back"),
            Self::ChangeClass { id, class } => format!("makes `{id}` a {class}"),
            Self::Rename { id, to } => format!("renames `{id}` to `{to}`"),
        }
    }
}

/// Writes values as a sentence lists them: each in quotes, with commas between.
fn quoted(values: &[String]) -> String {
    let each: Vec<String> = values.iter().map(|value| format!("\"{value}\"")).collect();
    each.join(", ")
}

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
    /// it. A file that takes the element away and declares it again says its classes anew; one
    /// that only takes it away leaves what it was, for `put-back` to read.
    fn types(&self, id: &str) -> Option<Vec<String>> {
        let mut types = None;
        for part in &self.parts {
            let declared = part.elements.iter().find(|element| element.id == id);
            let anew = part.retract.iter().any(|retracted| retracted == id);
            if let Some(element) = declared
                && (anew || types.is_none())
            {
                types = Some(element.types.clone());
            }
        }
        types
    }

    /// Holds an id to what a new element's may be: not one the model has or had, and written as
    /// an id is.
    fn free(&self, id: &str) -> Result<(), Error> {
        if self.types(id).is_some() {
            return Err(Error::Invalid(format!(
                "`{}` already has an element with the id `{id}`, or had one that was removed. \
                 `suggest-id` proposes one that is free.",
                self.target.id
            )));
        }
        let fits = id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            && id.chars().next().is_some_and(|c| c != '-');
        if !fits {
            return Err(Error::Invalid(format!(
                "`{id}` cannot be an element's id: an id is letters, digits, `-` and `_`, and \
                 does not begin with `-`."
            )));
        }
        Ok(())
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

    /// Makes the error for a link the bench cannot write again: one with another model's element.
    fn foreign(&self, stood: &ThingDetails, other: &str) -> Error {
        Error::Invalid(format!(
            "`{}` has a link with `{other}`, which is another model's, and the bench cannot write \
             that link again. Make this change by writing the file by hand.",
            stood.short
        ))
    }

    /// Declares an element as it stands in what Gulliver reads, under an id and of classes: its
    /// values and its links out.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when a link goes to an element of an imported model.
    fn declared(
        &self,
        id: &str,
        types: Vec<String>,
        stood: &ThingDetails,
    ) -> Result<ElementPart, Error> {
        let mut element = ElementPart {
            id: id.to_string(),
            types,
            properties: BTreeMap::new(),
            references: BTreeMap::new(),
        };
        for property in &stood.properties {
            let values = element.properties.entry(property.name.clone()).or_default();
            values.push(property.value.clone());
        }
        for link in &stood.out {
            let to = self.own_id(&link.id);
            let to = to.ok_or_else(|| self.foreign(stood, &link.label))?;
            let reached = element.references.entry(link.name.clone()).or_default();
            reached.push(to);
        }
        Ok(element)
    }

    /// Writes the links other elements have to one as it stood, as links to `id`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when a link comes from an element of an imported model.
    fn links_to(&self, id: &str, stood: &ThingDetails) -> Result<Vec<LinkPart>, Error> {
        let link = |link: &thing::Linked| {
            let source = self.own_id(&link.id);
            Ok(LinkPart {
                source: source.ok_or_else(|| self.foreign(stood, &link.label))?,
                property: link.name.clone(),
                target: id.to_string(),
            })
        };
        stood.into.iter().map(link).collect()
    }

    /// Declares an element again, as it stood in what Gulliver read: its values and its links
    /// out, with the links to it.
    fn declared_again(
        &self,
        id: &str,
        stood: &ThingDetails,
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        let types = self.types(id).unwrap_or_default();
        part.elements.push(self.declared(id, types, stood)?);
        part.links.extend(self.links_to(id, stood)?);
        Ok(())
    }

    /// Makes an element one of another class: takes it away and declares it again, whole, as
    /// Gulliver says an element is replaced. The links to it are to its id, and stand.
    fn change_class(&mut self, id: &str, class: &str, part: &mut ModelPart) -> Result<(), Error> {
        let (id, now) = self.own(id)?;
        let is = self.types(&id).unwrap_or_default();
        if is.iter().map(|class| last(class)).eq([last(class)]) {
            return Err(Error::Invalid(format!("`{id}` is already a {class}.")));
        }
        part.elements
            .push(self.declared(&id, vec![class.to_string()], &now)?);
        part.retract.push(id);
        Ok(())
    }

    /// Gives an element another id: takes it away with the links to it, and declares it under the
    /// new id as it stood, with those links.
    fn rename(&mut self, id: &str, to: &str, part: &mut ModelPart) -> Result<(), Error> {
        let (id, now) = self.own(id)?;
        if id == to {
            return Err(Error::Invalid(format!("`{id}` is its id already.")));
        }
        self.free(to)?;
        let renamed = |end: String| if end == id { to.to_string() } else { end };
        let mut element = self.declared(to, self.types(&id).unwrap_or_default(), &now)?;
        for reached in element.references.values_mut() {
            *reached = std::mem::take(reached).into_iter().map(renamed).collect();
        }
        // A link it has to itself is among its own, and is not written twice.
        let from_others = |link: &LinkPart| link.source != id;
        let links: Vec<LinkPart> = self.links_to(to, &now)?;
        let links: Vec<LinkPart> = links.into_iter().filter(from_others).collect();
        part.unlink.extend(links.iter().map(|link| LinkPart {
            target: id.clone(),
            ..link.clone()
        }));
        part.links.extend(links);
        part.elements.push(element);
        part.retract.push(id);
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
    fn apply(&mut self, operation: &ModelOperation, part: &mut ModelPart) -> Result<(), Error> {
        use ModelOperation as Does;
        match operation {
            Does::AddElement {
                id,
                class,
                properties,
            } => self.add_element(id, class, properties, part),
            Does::SetProperty {
                id,
                property,
                values,
            } => self.set_property(id, property, values, part),
            Does::TakeValue {
                id,
                property,
                value,
            } => self.take_value(id, property, value.as_deref(), part),
            Does::Link {
                source,
                property,
                target,
            } => self.link(source, property, target, part),
            Does::Unlink {
                source,
                property,
                target,
            } => self.unlink(source, property, target, part),
            Does::RemoveElement { id } => self.remove_element(id, part),
            Does::PutBack { id } => self.put_back(id, part),
            Does::ChangeClass { id, class } => self.change_class(id, class, part),
            Does::Rename { id, to } => self.rename(id, to, part),
        }
    }

    /// Declares a new element, of an id the model does not have.
    fn add_element(
        &self,
        id: &str,
        class: &str,
        properties: &BTreeMap<String, Vec<String>>,
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        self.free(id)?;
        part.elements.push(ElementPart {
            id: id.to_string(),
            types: vec![class.to_string()],
            properties: properties.clone(),
            references: BTreeMap::new(),
        });
        Ok(())
    }

    /// Gives a property of an element these values: takes away what it had, then declares them.
    fn set_property(
        &mut self,
        id: &str,
        property: &str,
        values: &[String],
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        if values.is_empty() {
            return Err(Error::Invalid(format!(
                "`set-property` needs at least one value. `take-value` takes every value of \
                 `{property}` away."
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
                property: property.to_string(),
                value: None,
            });
        }
        part.elements.push(ElementPart {
            types: self.types(&id).unwrap_or_default(),
            id,
            properties: BTreeMap::from([(property.to_string(), values.to_vec())]),
            references: BTreeMap::new(),
        });
        Ok(())
    }

    /// Takes one value of a property away from an element, or with no value named, every one.
    fn take_value(
        &mut self,
        id: &str,
        property: &str,
        value: Option<&str>,
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        let (id, now) = self.own(id)?;
        if !has(&now, property) {
            return Err(Error::Invalid(format!(
                "`{id}` has no value for `{property}` to take away."
            )));
        }
        part.unset.push(UnsetPart {
            id,
            property: property.to_string(),
            value: value.map(str::to_string),
        });
        Ok(())
    }

    /// Links two elements that are not linked so already.
    fn link(
        &mut self,
        source: &str,
        property: &str,
        target: &str,
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        if self.is_linked(source, property, target) {
            return Err(Error::Invalid(format!(
                "`{source}` is already linked to `{target}` by `{property}`."
            )));
        }
        part.links.push(LinkPart {
            source: self.end(source)?,
            property: property.to_string(),
            target: self.end(target)?,
        });
        Ok(())
    }

    /// Takes away a link there is between two elements.
    fn unlink(
        &mut self,
        source: &str,
        property: &str,
        target: &str,
        part: &mut ModelPart,
    ) -> Result<(), Error> {
        let (source, target) = (self.end(source)?, self.end(target)?);
        if !self.is_linked(&source, property, &target) {
            return Err(Error::Invalid(format!(
                "`{source}` has no link to `{target}` by `{property}` to take away."
            )));
        }
        part.unlink.push(LinkPart {
            source,
            property: property.to_string(),
            target,
        });
        Ok(())
    }

    /// Removes an element of the model's own, and the links its other elements have to it.
    fn remove_element(&mut self, id: &str, part: &mut ModelPart) -> Result<(), Error> {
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
        Ok(())
    }
}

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

/// Returns whether an element has a value for a property, named bare or as `label:name`.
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
    operation: &ModelOperation,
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
