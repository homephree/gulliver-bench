//! The operations on a schema, each written as a part of the schema. A later part that declares a
//! class again adds to it, and one that declares a property again replaces what the property
//! allowed: that is Gulliver's rule for parts, and all these operations use.
//!
//! Taking a class or a property away is not offered here yet (DESIGN.md §4.3).

use super::{Operation, gathered, parts_of, yaml};
use crate::Error;
use crate::kernel::{self, ClassPart, Kernel, LinkTypePart, ListPart, PropertyPart, SchemaPart};
use crate::library::Target;

/// A schema as its files write it.
struct Schema<'a> {
    target: &'a Target,
    /// Every file of the schema, in the order Gulliver reads them.
    parts: Vec<SchemaPart>,
}

impl Schema<'_> {
    /// Returns a part of the schema that says nothing yet, with the labels its files write
    /// imported classes with.
    fn blank(&self) -> SchemaPart {
        kernel::schema_part(
            &self.target.id,
            gathered(self.parts.iter().map(|part| &part.imports)),
        )
    }

    /// Returns every declaration of a class in the schema's own files.
    fn class(&self, name: &str) -> impl Iterator<Item = &ClassPart> {
        let declared = self.parts.iter().flat_map(|part| &part.classes);
        declared.filter(move |class| class.name == name)
    }

    /// Returns the last declaration of a link type in the schema's own files.
    fn link_type(&self, name: &str) -> Option<&LinkTypePart> {
        let declared = self.parts.iter().flat_map(|part| &part.relationships);
        declared.rev().find(|link| link.name == name)
    }

    /// Returns whether the schema's own files declare a list of allowed values of this name.
    fn has_list(&self, name: &str) -> bool {
        let mut declared = self.parts.iter().flat_map(|part| &part.enums);
        declared.any(|list| list.name == name)
    }

    /// Returns the name of one of the schema's own classes, however the person named it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the schema's own files declare no such class.
    fn own_class(&self, said: &str) -> Result<String, Error> {
        let name = kernel::short(said);
        if self.class(name).next().is_none() {
            return Err(self.missing("class", name));
        }
        Ok(name.to_string())
    }

    /// Makes the error for something the schema's own files do not declare.
    fn missing(&self, what: &str, name: &str) -> Error {
        Error::NotFound(format!(
            "`{}` declares no {what} named `{name}`. One that comes from a schema it imports is \
             changed in that schema.",
            self.target.id
        ))
    }

    /// Makes the error for a name the schema already uses.
    fn taken(&self, what: &str, name: &str) -> Error {
        Error::Invalid(format!(
            "`{}` already has a {what} named `{name}`.",
            self.target.id
        ))
    }

    /// Writes an operation into a part of the schema.
    fn apply(&self, operation: &Operation, part: &mut SchemaPart) -> Result<(), Error> {
        match operation {
            Operation::AddClass {
                name,
                package,
                extends,
                description,
            } => {
                if self.class(name).next().is_some() {
                    return Err(self.taken("class", name));
                }
                part.classes.push(ClassPart {
                    extends: extends.clone(),
                    package: package.clone(),
                    description: description.clone(),
                    ..again(name)
                });
            }
            Operation::AddProperty {
                class,
                name,
                range,
                required,
                multivalued,
                description,
            } => {
                let class = self.own_class(class)?;
                if self.has_property(&class, name) {
                    return Err(Error::Invalid(format!(
                        "`{class}` already has a property named `{name}`. `allow` sets what it \
                         allows."
                    )));
                }
                let property = PropertyPart {
                    name: name.clone(),
                    range: range.clone(),
                    required: *required,
                    multivalued: *multivalued,
                    description: description.clone(),
                };
                part.classes.push(ClassPart {
                    properties: vec![property],
                    ..again(&class)
                });
            }
            Operation::Allow {
                class,
                property,
                range,
                required,
                multivalued,
            } => {
                let class = self.own_class(class)?;
                let Some(now) = self.property(&class, property) else {
                    return Err(Error::NotFound(format!(
                        "`{class}` declares no property named `{property}`. `add-property` adds \
                         one; a property it inherits is changed on the class that declares it."
                    )));
                };
                let property = PropertyPart {
                    range: range.clone(),
                    required: *required,
                    multivalued: *multivalued,
                    ..now.clone()
                };
                part.classes.push(ClassPart {
                    properties: vec![property],
                    ..again(&class)
                });
            }
            Operation::AddLinkType {
                name,
                source,
                target,
                description,
            } => {
                if self.link_type(name).is_some() {
                    return Err(self.taken("link type", name));
                }
                part.relationships.push(LinkTypePart {
                    name: name.clone(),
                    source: source.clone(),
                    target: target.clone(),
                    properties: Vec::new(),
                    description: description.clone(),
                });
            }
            Operation::AddAllowedValue { list, value } => {
                if !self.has_list(list) {
                    return Err(self.missing("list of allowed values", list));
                }
                part.enums.push(ListPart {
                    name: list.clone(),
                    values: vec![value.clone()],
                    value_descriptions: Default::default(),
                    description: None,
                });
            }
            Operation::Describe { name, description } => {
                let name = kernel::short(name);
                if self.class(name).next().is_some() {
                    part.classes.push(ClassPart {
                        description: Some(description.clone()),
                        ..again(name)
                    });
                } else if let Some(link) = self.link_type(name) {
                    part.relationships.push(LinkTypePart {
                        properties: Vec::new(),
                        description: Some(description.clone()),
                        ..link.clone()
                    });
                } else {
                    return Err(self.missing("class or link type", name));
                }
            }
            _ => unreachable!("`change` gives a schema only a schema's operations"),
        }
        Ok(())
    }

    /// Returns the last declaration of a property of a class in the schema's own files.
    fn property(&self, class: &str, name: &str) -> Option<&PropertyPart> {
        let declared = self.class(class).flat_map(|class| &class.properties);
        declared.filter(|property| property.name == name).last()
    }

    /// Returns whether the schema's own files give a class a property of this name.
    fn has_property(&self, class: &str, name: &str) -> bool {
        self.property(class, name).is_some()
    }
}

/// Makes a declaration of a class that says nothing new of it: what a later part adds to.
fn again(name: &str) -> ClassPart {
    ClassPart {
        name: name.to_string(),
        extends: Vec::new(),
        r#abstract: false,
        package: None,
        description: None,
        properties: Vec::new(),
    }
}

/// Writes the part of a schema that makes one change, as the YAML Gulliver reads.
///
/// # Errors
///
/// As the operations say: [`Error::NotFound`] and [`Error::Invalid`] for what is not there, not
/// the schema's own, or already there.
pub fn part(kernel: &mut Kernel, target: &Target, operation: &Operation) -> Result<String, Error> {
    let parts = parts_of(kernel, target, kernel::read_schema)?;
    let schema = Schema { target, parts };
    let mut part = schema.blank();
    schema.apply(operation, &mut part)?;
    yaml(&part)
}
