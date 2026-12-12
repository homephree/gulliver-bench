//! The operations on a schema, each written as a part of the schema. A later part that declares a
//! class again adds to it, and one that declares a property again replaces what the property
//! allowed: that is Gulliver's rule for parts, and all these operations use.
//!
//! Taking a class or a property away is not offered here yet (DESIGN.md §4.3).

use super::{gathered, parts_of, yaml};
use crate::Error;
use crate::kernel::{self, ClassPart, Kernel, LinkTypePart, ListPart, PropertyPart, SchemaPart};
use crate::library::Target;
use schemars::JsonSchema;
use serde::Deserialize;
use strum::{IntoStaticStr, VariantNames};

/// One edit of a schema. Its classes are named by id, by the last part of the id, or by name.
#[derive(Debug, Clone, Deserialize, JsonSchema, IntoStaticStr, VariantNames)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
#[strum(serialize_all = "kebab-case")]
pub enum SchemaOperation {
    /// Schema: adds a class.
    AddClass {
        /// The new class's name.
        name: String,
        /// The package it sits in.
        package: Option<String>,
        /// The classes it is a kind of.
        #[serde(default)]
        extends: Vec<String>,
        /// What the class is for.
        description: Option<String>,
    },
    /// Schema: adds a property to a class.
    AddProperty {
        /// The class.
        class: String,
        /// The new property's name.
        name: String,
        /// What it holds: `string`, `integer`, `boolean`, `decimal`, `date`, `datetime`, a class
        /// or a list of allowed values.
        range: String,
        /// Whether every element of the class must have it.
        #[serde(default)]
        required: bool,
        /// Whether it may have more than one value.
        #[serde(default)]
        multivalued: bool,
        /// What the property is for.
        description: Option<String>,
    },
    /// Schema: sets what a property of a class allows, in place of what it allowed.
    Allow {
        /// The class.
        class: String,
        /// The property's name.
        property: String,
        /// What it holds, as for `add-property`.
        range: String,
        /// Whether every element of the class must have it.
        #[serde(default)]
        required: bool,
        /// Whether it may have more than one value.
        #[serde(default)]
        multivalued: bool,
    },
    /// Schema: adds a link type, a kind of link with a name of its own.
    AddLinkType {
        /// The new link type's name.
        name: String,
        /// The classes a link of this type may leave.
        source: Vec<String>,
        /// The classes it may arrive at.
        target: Vec<String>,
        /// What the link type is for.
        description: Option<String>,
    },
    /// Schema: adds a value to a list of allowed values.
    AddAllowedValue {
        /// The list's name.
        list: String,
        /// The new value.
        value: String,
    },
    /// Schema: says what a class or a link type is for.
    Describe {
        /// The class or link type.
        name: String,
        /// What it is for.
        description: String,
    },
}

impl SchemaOperation {
    /// Returns the class, link type or list the operation is done to.
    pub(super) fn subject(&self) -> &str {
        match self {
            Self::AddClass { name, .. }
            | Self::AddLinkType { name, .. }
            | Self::Describe { name, .. } => name,
            Self::AddProperty { class, .. } | Self::Allow { class, .. } => class,
            Self::AddAllowedValue { list, .. } => list,
        }
    }

    /// Returns the class the operation brings into being, when it does.
    pub(super) fn adds(&self) -> Option<&str> {
        match self {
            Self::AddClass { name, .. } => Some(name),
            _ => None,
        }
    }

    /// Says what the operation does, as a person would.
    pub(super) fn says(&self) -> String {
        match self {
            Self::AddClass { name, .. } => format!("adds the class `{name}`"),
            Self::AddProperty { class, name, .. } => {
                format!("adds the property `{name}` to `{class}`")
            }
            Self::Allow {
                class,
                property,
                range,
                ..
            } => format!("sets `{property}` of `{class}` to allow {range}"),
            Self::AddLinkType { name, .. } => format!("adds the link type `{name}`"),
            Self::AddAllowedValue { list, value } => {
                format!("adds \"{value}\" to the allowed values `{list}`")
            }
            Self::Describe { name, .. } => format!("describes `{name}`"),
        }
    }
}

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
    fn apply(&self, operation: &SchemaOperation, part: &mut SchemaPart) -> Result<(), Error> {
        use SchemaOperation as Does;
        match operation {
            Does::AddClass {
                name,
                package,
                extends,
                description,
            } => self.add_class(
                name,
                package.as_deref(),
                extends,
                description.as_deref(),
                part,
            ),
            Does::AddProperty {
                class,
                name,
                range,
                required,
                multivalued,
                description,
            } => {
                let property = PropertyPart {
                    name: name.clone(),
                    range: range.clone(),
                    required: *required,
                    multivalued: *multivalued,
                    description: description.clone(),
                };
                self.add_property(class, property, part)
            }
            Does::Allow {
                class,
                property,
                range,
                required,
                multivalued,
            } => self.allow(class, property, range, *required, *multivalued, part),
            Does::AddLinkType {
                name,
                source,
                target,
                description,
            } => self.add_link_type(name, source, target, description.as_deref(), part),
            Does::AddAllowedValue { list, value } => self.add_allowed_value(list, value, part),
            Does::Describe { name, description } => self.describe(name, description, part),
        }
    }

    /// Declares a class of a name the schema does not have.
    fn add_class(
        &self,
        name: &str,
        package: Option<&str>,
        extends: &[String],
        description: Option<&str>,
        part: &mut SchemaPart,
    ) -> Result<(), Error> {
        if self.class(name).next().is_some() {
            return Err(self.taken("class", name));
        }
        part.classes.push(ClassPart {
            extends: extends.to_vec(),
            package: package.map(str::to_string),
            description: description.map(str::to_string),
            ..again(name)
        });
        Ok(())
    }

    /// Gives one of the schema's own classes a property it does not have.
    fn add_property(
        &self,
        class: &str,
        property: PropertyPart,
        part: &mut SchemaPart,
    ) -> Result<(), Error> {
        let class = self.own_class(class)?;
        if self.has_property(&class, &property.name) {
            return Err(Error::Invalid(format!(
                "`{class}` already has a property named `{}`. `allow` sets what it allows.",
                property.name
            )));
        }
        part.classes.push(ClassPart {
            properties: vec![property],
            ..again(&class)
        });
        Ok(())
    }

    /// Declares a property of a class again, allowing what is said here in place of what it
    /// allowed.
    fn allow(
        &self,
        class: &str,
        property: &str,
        range: &str,
        required: bool,
        multivalued: bool,
        part: &mut SchemaPart,
    ) -> Result<(), Error> {
        let class = self.own_class(class)?;
        let Some(now) = self.property(&class, property) else {
            return Err(Error::NotFound(format!(
                "`{class}` declares no property named `{property}`. `add-property` adds one; a \
                 property it inherits is changed on the class that declares it."
            )));
        };
        let property = PropertyPart {
            range: range.to_string(),
            required,
            multivalued,
            ..now.clone()
        };
        part.classes.push(ClassPart {
            properties: vec![property],
            ..again(&class)
        });
        Ok(())
    }

    /// Declares a link type of a name the schema does not have.
    fn add_link_type(
        &self,
        name: &str,
        source: &[String],
        target: &[String],
        description: Option<&str>,
        part: &mut SchemaPart,
    ) -> Result<(), Error> {
        if self.link_type(name).is_some() {
            return Err(self.taken("link type", name));
        }
        part.relationships.push(LinkTypePart {
            name: name.to_string(),
            source: source.to_vec(),
            target: target.to_vec(),
            properties: Vec::new(),
            description: description.map(str::to_string),
        });
        Ok(())
    }

    /// Adds a value to a list of allowed values the schema has.
    fn add_allowed_value(
        &self,
        list: &str,
        value: &str,
        part: &mut SchemaPart,
    ) -> Result<(), Error> {
        if !self.has_list(list) {
            return Err(self.missing("list of allowed values", list));
        }
        part.enums.push(ListPart {
            name: list.to_string(),
            values: vec![value.to_string()],
            value_descriptions: Default::default(),
            description: None,
        });
        Ok(())
    }

    /// Says what a class or a link type is for, by declaring it again with the description.
    fn describe(&self, name: &str, description: &str, part: &mut SchemaPart) -> Result<(), Error> {
        let name = kernel::short(name);
        if self.class(name).next().is_some() {
            part.classes.push(ClassPart {
                description: Some(description.to_string()),
                ..again(name)
            });
        } else if let Some(link) = self.link_type(name) {
            part.relationships.push(LinkTypePart {
                properties: Vec::new(),
                description: Some(description.to_string()),
                ..link.clone()
            });
        } else {
            return Err(self.missing("class or link type", name));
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
pub fn part(
    kernel: &mut Kernel,
    target: &Target,
    operation: &SchemaOperation,
) -> Result<String, Error> {
    let parts = parts_of(kernel, target, kernel::read_schema)?;
    let schema = Schema { target, parts };
    let mut part = schema.blank();
    schema.apply(operation, &mut part)?;
    yaml(&part)
}
