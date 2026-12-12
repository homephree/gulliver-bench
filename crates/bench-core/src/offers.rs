//! What can be added or set (DESIGN.md §5.5): the classes an element or a class can be made
//! from, the properties a thing may be given, what a property may hold, and what was removed and
//! can be put back. The page's forms are filled from this, so the page holds no rule about what a
//! schema allows.

use crate::Error;
use crate::kernel::{self, Kernel};
use crate::library::{self, Kind, Target};
use crate::project::Project;
use crate::thing::{self, ThingDetails, ThingKind};
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What a property holds when it holds no class: Gulliver's own kinds of value.
const VALUES: &[&str] = &[
    "string", "integer", "boolean", "decimal", "date", "datetime",
];

/// What a class's details call the link from a kind of it.
const EXTENDED_BY: &str = "extended by";

/// What `offers` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The schema or model being changed, with its kind: `schema:@id` or `model:@id`.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub variant: Variant,
    /// The class or element that is selected: its id in full, the last part of its id, or its
    /// name. Without it, only what can be added is answered.
    pub id: Option<String>,
}

/// A class that can be chosen.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct OfferedClass {
    /// The class's name, as a change writes it.
    pub name: String,
    /// The package it is in.
    pub package: String,
}

/// An element a link can be made to.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct OfferedElement {
    /// The last part of its id, as a change writes it.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its class, by the last part of the class's id.
    pub class: String,
}

/// A property the selected thing may be given, or has.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct OfferedProperty {
    /// The property's name.
    pub name: String,
    /// What it holds: a kind of value, or a class's name.
    pub holds: String,
    /// Whether it holds a class, and so is a link to another element.
    pub link: bool,
    /// Whether it may have more than one value.
    pub many: bool,
    /// What it is for, as the schema says.
    pub about: Option<String>,
    /// For a link of a selected element: the elements it can be made to. They are the model's
    /// elements of the class the link holds, or of a kind of that class, less those the element
    /// is linked to this way already.
    pub to: Vec<OfferedElement>,
}

/// What `offers` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Offers {
    /// For a model, the classes a new element can be of. For a schema, its classes: what a new
    /// class can be a kind of, and what a property can hold.
    pub classes: Vec<OfferedClass>,
    /// For a schema, the packages a new class can sit in.
    pub packages: Vec<String>,
    /// For a schema, the kinds of value a property can hold, before the classes.
    pub values: Vec<&'static str>,
    /// The properties of the selected thing: for an element, those its class allows; for a class,
    /// its own and those it inherits.
    pub properties: Vec<OfferedProperty>,
    /// For a model, the ids of the elements that were removed and can be put back.
    pub removed: Vec<String>,
}

/// Lists the classes of some schemas, by package.
fn classes(kernel: &mut Kernel, schemas: &[Target]) -> Result<Vec<OfferedClass>, Error> {
    let mut all = Vec::new();
    for schema in schemas {
        for package in library::contents(kernel, schema)?.packages {
            let offered = |class: library::Thing| OfferedClass {
                name: class.short,
                package: package.name.clone(),
            };
            all.extend(package.things.into_iter().map(offered));
        }
    }
    Ok(all)
}

/// Lists the classes a schema holds, or those a model's elements can be of.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library.
pub(crate) fn classes_of(kernel: &mut Kernel, target: &Target) -> Result<Vec<OfferedClass>, Error> {
    let schemas = match target.kind {
        Kind::Schema => vec![target.clone()],
        Kind::Model => schemas_of(kernel, target)?,
    };
    classes(kernel, &schemas)
}

/// Lists the properties a class has, as what can be set.
fn properties(class: &ThingDetails) -> Vec<OfferedProperty> {
    let offered = |held: &thing::Property| OfferedProperty {
        name: held.name.clone(),
        holds: held.value.clone(),
        link: held.to.is_some(),
        many: held.note.is_some(),
        about: held.about.clone(),
        to: Vec::new(),
    };
    class.properties.iter().map(offered).collect()
}

/// Describes a class or an element as the reading in hand has it.
fn described(
    project: &Project,
    kernel: &mut Kernel,
    target: &Target,
    id: &str,
) -> Result<ThingDetails, Error> {
    let ask = thing::Ask {
        target: target.clone(),
        variant: Variant::Common,
        against: None,
        id: id.to_string(),
    };
    thing::thing(project, kernel, &ask)
}

/// Names a class and every kind of it, however far down. A class the schema does not have, as
/// when another schema has it, is named alone.
fn class_and_kinds(
    project: &Project,
    kernel: &mut Kernel,
    schema: &Target,
    class: &str,
) -> Result<Vec<String>, Error> {
    let mut names: Vec<String> = Vec::new();
    let mut to_ask = vec![class.to_string()];
    while let Some(id) = to_ask.pop() {
        let name = kernel::short(&id).to_string();
        if names.contains(&name) {
            continue;
        }
        names.push(name);
        match described(project, kernel, schema, &id) {
            Ok(class) => {
                let kinds = class
                    .into
                    .into_iter()
                    .filter(|link| link.name == EXTENDED_BY);
                to_ask.extend(kinds.map(|link| link.id));
            }
            Err(Error::NotFound(_)) => {}
            Err(other) => return Err(other),
        }
    }
    Ok(names)
}

/// Fills in, for each link the selected element may be given, the elements it can be made to.
fn link_targets(
    project: &Project,
    kernel: &mut Kernel,
    (model, element): (&Target, &ThingDetails),
    (schema, class): (&Target, &ThingDetails),
    offered: &mut [OfferedProperty],
) -> Result<(), Error> {
    let packages = library::contents(kernel, model)?.packages;
    let elements: Vec<library::Thing> = packages.into_iter().flat_map(|p| p.things).collect();
    for (held, offered) in class.properties.iter().zip(offered) {
        let Some(holds) = &held.to else { continue };
        let classes = class_and_kinds(project, kernel, schema, &holds.id)?;
        let linked = |to: &library::Thing| {
            let this_way = |link: &thing::Linked| link.name == held.name && link.id == to.id;
            element.out.iter().any(this_way)
        };
        let fits = |to: &&library::Thing| classes.contains(&to.class) && !linked(to);
        let offer = |to: &library::Thing| OfferedElement {
            id: to.short.clone(),
            name: to.name.clone(),
            class: to.class.clone(),
        };
        offered.to = elements.iter().filter(fits).map(offer).collect();
    }
    Ok(())
}

/// Returns the schemas a model is written with, as targets.
fn schemas_of(kernel: &mut Kernel, model: &Target) -> Result<Vec<Target>, Error> {
    let listing = kernel.listing()?;
    let found = listing
        .entries
        .into_iter()
        .find(|listed| &listed.target == model);
    let ids = found.map(|listed| listed.schemas).unwrap_or_default();
    Ok(ids.iter().map(|id| Target::schema(id)).collect())
}

/// Returns the ids of the elements a model's files removed and none has declared since.
fn removed(kernel: &mut Kernel, model: &Target) -> Result<Vec<String>, Error> {
    let files = kernel.parts(model)?;
    let mut gone: Vec<String> = Vec::new();
    for file in &files {
        let Ok(part) = kernel::read_model(file) else {
            continue;
        };
        gone.retain(|id| !part.elements.iter().any(|element| &element.id == id));
        gone.extend(part.retract);
    }
    gone.sort();
    gone.dedup();
    Ok(gone)
}

/// Says what can be added to a schema or a model, and what the selected thing may be given.
///
/// # Errors
///
/// [`Error::NotFound`] when the target or the thing is not there, and [`Error::Project`] when
/// Gulliver cannot read the library.
pub fn offers(project: &Project, kernel: &mut Kernel, ask: &Ask) -> Result<Offers, Error> {
    let Ask { target, id, .. } = ask;
    let selected = match id {
        Some(id) => Some(described(project, kernel, target, id)?),
        None => None,
    };
    let classes = classes_of(kernel, target)?;
    let class_of = |element: &ThingDetails| {
        let class = element.class.as_ref()?;
        Some((
            class.target.as_ref()?.parse::<Target>().ok()?,
            class.id.clone(),
        ))
    };
    let properties = match &selected {
        Some(class) if class.kind == ThingKind::Class => properties(class),
        Some(element) => match class_of(element) {
            Some((schema, class)) => {
                let class = described(project, kernel, &schema, &class)?;
                let mut offered = properties(&class);
                let (of, by) = ((target, element), (&schema, &class));
                link_targets(project, kernel, of, by, &mut offered)?;
                offered
            }
            None => Vec::new(),
        },
        None => Vec::new(),
    };
    let is_schema = target.kind == Kind::Schema;
    let mut packages: Vec<String> = classes.iter().map(|class| class.package.clone()).collect();
    packages.dedup();
    Ok(Offers {
        packages: if is_schema { packages } else { Vec::new() },
        values: if is_schema {
            VALUES.to_vec()
        } else {
            Vec::new()
        },
        removed: if is_schema {
            Vec::new()
        } else {
            removed(kernel, target)?
        },
        classes,
        properties,
    })
}
