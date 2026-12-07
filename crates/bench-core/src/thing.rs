//! One thing, as the properties pane shows it (DESIGN.md §5.4): what it is, its properties with the
//! file that says each, and its links out and in, each of them another thing to select.
//!
//! The page asks this for whatever is selected and draws the answer as it comes: a class and an
//! element answer in the same shape. Where a thing is said is always `common` at this step; a
//! variant and a person's own changes come with B2.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::library::{self, Kind, Parts};
use crate::project::Project;
use crate::views::{self, Whole};
use bench_view::{LinkKind, Node};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap, HashSet};
use ts_rs::TS;

const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const COMMENT: &str = "http://www.w3.org/2000/01/rdf-schema#comment";
/// Every property a schema's classes are given, with the file that says it and what it is for.
const SHAPES: &str = "SELECT ?g ?class ?p ?about WHERE { GRAPH ?g { ?s sh:targetClass ?class ; \
    sh:property ?ps . ?ps sh:path ?p . OPTIONAL { ?ps sh:description ?about } } }";

/// What `thing` answers: one class or element, as the properties pane shows it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ThingDetails {
    /// The target it was found in.
    pub target: String,
    pub kind: ThingKind,
    /// Its id in full.
    pub id: String,
    /// The last part of its id.
    pub short: String,
    /// Its name in full, however a picture has to cut it short.
    pub name: String,
    /// An element's class. A class has none.
    pub class: Option<ElementClass>,
    /// The package it is in: a class's own, or an element's class's.
    pub package: Option<String>,
    /// What a class is for, as its schema says.
    pub about: Option<String>,
    /// The files that say anything of it, as the project shows them.
    pub files: Vec<String>,
    /// A class's properties, its own and then those it inherits. An element's values, its name and
    /// description first.
    pub properties: Vec<Property>,
    /// Its links to other things.
    pub out: Vec<Linked>,
    /// Other things' links to it.
    #[serde(rename = "in")]
    pub into: Vec<Linked>,
    /// The name of the view that shows it with what is around it.
    pub around: &'static str,
}

/// Whether a thing is a class of a schema or an element of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum ThingKind {
    Class,
    Element,
}

/// The class of an element.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ElementClass {
    /// The class's id in full.
    pub id: String,
    /// The last part of the class's id.
    pub name: String,
    /// The schema that has the class, as a target to open. Absent when none of the model's schemas
    /// has it.
    pub target: Option<String>,
}

/// One property of a thing. For a class it is a property the class is given, and `value` is its
/// range; for an element it is a value the element has.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Property {
    pub name: String,
    pub value: String,
    /// For a class's property that may have more than one value: how many.
    pub note: Option<&'static str>,
    /// What a class's property is for, as the schema says.
    pub about: Option<String>,
    /// The name of the class a property is inherited from. Absent for a thing's own.
    pub from: Option<String>,
    /// The class a class's property refers to.
    pub to: Option<RefersTo>,
    #[serde(flatten)]
    pub source: Source,
}

/// The class a property refers to.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct RefersTo {
    pub id: String,
    pub label: String,
}

/// A link to or from a thing, with the thing at its other end.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Linked {
    /// The link's name: a property, a relationship, `extends` or `extended by`.
    pub name: String,
    /// The id of the thing at the other end.
    pub id: String,
    /// The name of the thing at the other end.
    pub label: String,
    /// What the thing at the other end is: a class's package, or an element's class.
    pub kind: Option<String>,
    #[serde(flatten)]
    pub source: Source,
}

/// Where something is said: the file that says it, and whose that file is.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Source {
    /// The file, as the project shows it. Absent when Gulliver cannot say which file it was.
    pub file: Option<String>,
    /// Whose the file is. Absent when there is no file.
    #[serde(rename = "where")]
    pub owner: Option<Owner>,
}

/// Whose a file is. Until there are variants, every file is common's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Owner {
    /// What everyone works from.
    Common,
}

impl Source {
    /// Returns the source that is one of common's files, or no source when there is no file.
    fn common(file: Option<String>) -> Source {
        Source {
            owner: file.as_ref().map(|_| Owner::Common),
            file,
        }
    }
}

/// Writes an IRI as a query does. Ids come from Gulliver, but nothing that could close the brackets
/// goes into a query.
///
/// # Errors
///
/// [`Error::Project`] when the id holds a character an IRI in a query cannot.
fn written(iri: &str) -> Result<String, Error> {
    if iri.is_empty()
        || iri.chars().any(|c| {
            c.is_whitespace() || matches!(c, '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`' | '\\')
        })
    {
        return Err(Error::Project(format!(
            "`{iri}` cannot be asked about: it is not written as an id"
        )));
    }
    Ok(format!("<{iri}>"))
}

/// The place of an element's property among its properties: its name, then its description, then
/// the rest.
fn rank(property: &str) -> u8 {
    match property {
        "name" => 0,
        "description" => 1,
        _ => 2,
    }
}

/// Describes one thing of a target. `said` is its id in full, the last part of its id, or its name.
///
/// # Errors
///
/// [`Error::Invalid`] when `target` is not written as a target; [`Error::NotFound`] when the target
/// is not on the library or holds no such thing; [`Error::Project`] when Gulliver cannot read it.
pub fn thing(
    project: &Project,
    kernel: &mut Kernel,
    target: &str,
    said: &str,
) -> Result<ThingDetails, Error> {
    let (of_schema, id) = library::target(target)?;
    let whole = views::whole(kernel, target, "name")?;
    // A name too long for its box is still the thing's name.
    let by_name = || {
        whole
            .name
            .iter()
            .find(|(_, name)| *name == said)
            .and_then(|(id, _)| views::named(&whole.graph, id))
    };
    let Some(node) = views::named(&whole.graph, said).or_else(by_name) else {
        return Err(Error::NotFound(format!(
            "`{said}` is not in {target}. `contents` lists what is, by package; a thing is named \
             by its id, the last part of its id, or its name."
        )));
    };
    let mut parts = Parts::default();
    let iri = written(&node.id)?;
    // What is said of it, and what is said to it, each with the part that says so.
    let of_it: Vec<(Option<String>, String, String, bool)> = kernel
        .select(
            of_schema,
            id,
            &format!(
                "SELECT ?g ?p ?o (isLiteral(?o) AS ?literal) WHERE {{ GRAPH ?g {{ {iri} ?p ?o }} }}"
            ),
        )?
        .rows
        .into_iter()
        .filter_map(|row| {
            let mut cells = row.into_iter();
            let (part, property, value, literal) = (
                cells.next()??,
                cells.next()??,
                cells.next()??,
                cells.next()??,
            );
            Some((
                parts.file(project, kernel, &part),
                property,
                value,
                literal == "true",
            ))
        })
        .collect();
    let to_it: HashMap<(String, String), Option<String>> = kernel
        .select(
            of_schema,
            id,
            &format!("SELECT ?g ?s ?p WHERE {{ GRAPH ?g {{ ?s ?p {iri} }} }}"),
        )?
        .rows
        .into_iter()
        .filter_map(|row| {
            let mut cells = row.into_iter();
            let (part, subject, property) = (cells.next()??, cells.next()??, cells.next()??);
            Some((
                (subject, short(&property).to_string()),
                parts.file(project, kernel, &part),
            ))
        })
        .collect();
    let files: BTreeSet<&String> = of_it
        .iter()
        .filter_map(|(file, ..)| file.as_ref())
        .collect();
    let by_id: HashMap<&str, &Node> = whole
        .graph
        .things()
        .into_iter()
        .map(|thing| (thing.id.as_str(), thing))
        .collect();
    let package = |thing: &str| whole.package.get(thing).cloned();
    // A link, with the thing at its other end: enough to show that thing and to select it.
    let link = |name: &str, thing: &str, file: &Option<String>| {
        let found = by_id.get(thing);
        let label = whole
            .name
            .get(thing)
            .cloned()
            .or_else(|| found.map(|node| node.label.clone()));
        let kind = if of_schema {
            package(thing)
        } else {
            found.and_then(|node| node.kind.clone())
        };
        Linked {
            name: name.to_string(),
            id: thing.to_string(),
            label: label.unwrap_or_else(|| short(thing).to_string()),
            kind,
            source: Source::common(file.clone()),
        }
    };
    let said_of = |property: &str, value: &str| {
        of_it
            .iter()
            .find(|(_, p, o, _)| short(p) == property && o == value)
            .and_then(|(file, ..)| file.clone())
    };

    let told = if of_schema {
        class(
            project, kernel, id, &whole, node, &of_it, &to_it, &mut parts, &link,
        )?
    } else {
        // An element: its literal properties, its name and description first; its links are the
        // model's links.
        let mut properties: Vec<Property> = of_it
            .iter()
            .filter(|(_, property, _, literal)| *literal && property != TYPE)
            .map(|(file, property, value, _)| Property {
                name: short(property).to_string(),
                value: value.clone(),
                source: Source::common(file.clone()),
                ..Property::default()
            })
            .collect();
        properties.sort_by(|a, b| {
            (rank(&a.name), &a.name, &a.value).cmp(&(rank(&b.name), &b.name, &b.value))
        });
        let out: Vec<Linked> = whole
            .graph
            .links
            .iter()
            .filter(|l| l.from == node.id)
            .map(|l| {
                link(
                    l.label.as_deref().unwrap_or_default(),
                    &l.to,
                    &said_of(l.label.as_deref().unwrap_or_default(), &l.to),
                )
            })
            .collect();
        let into: Vec<Linked> = whole
            .graph
            .links
            .iter()
            .filter(|l| l.to == node.id)
            .map(|l| {
                link(
                    l.label.as_deref().unwrap_or_default(),
                    &l.from,
                    &to_it
                        .get(&(l.from.clone(), l.label.clone().unwrap_or_default()))
                        .cloned()
                        .flatten(),
                )
            })
            .collect();
        // Its class, and the schema that has it: a click away.
        let class_iri = of_it
            .iter()
            .find(|(_, property, ..)| property == TYPE)
            .map(|(_, _, class, _)| class.clone());
        let class = match class_iri {
            Some(class_iri) => {
                let schemas: Vec<String> = kernel
                    .listing()?
                    .entries
                    .into_iter()
                    .filter(|listed| listed.kind == Kind::Model && listed.id == id)
                    .flat_map(|listed| listed.schemas)
                    .collect();
                let asked = format!(
                    "SELECT ?class WHERE {{ ?class a rdfs:Class . FILTER(?class = {}) }}",
                    written(&class_iri)?
                );
                let home = schemas.iter().find(|schema| {
                    kernel
                        .select(true, schema, &asked)
                        .is_ok_and(|table| !table.rows.is_empty())
                });
                Some(ElementClass {
                    name: short(&class_iri).to_string(),
                    target: home.map(|schema| format!("schema:@{schema}")),
                    id: class_iri,
                })
            }
            None => None,
        };
        Told {
            properties,
            out,
            into,
            about: None,
            class,
        }
    };
    Ok(ThingDetails {
        target: target.to_string(),
        kind: if of_schema {
            ThingKind::Class
        } else {
            ThingKind::Element
        },
        id: node.id.clone(),
        short: short(&node.id).to_string(),
        name: whole.name.get(&node.id).unwrap_or(&node.label).clone(),
        class: told.class,
        package: package(&node.id),
        about: told.about,
        files: files.into_iter().cloned().collect(),
        properties: told.properties,
        out: told.out,
        into: told.into,
        around: if of_schema { "around" } else { "neighbourhood" },
    })
}

/// What is told of a thing that differs between a class and an element.
struct Told {
    properties: Vec<Property>,
    out: Vec<Linked>,
    into: Vec<Linked>,
    about: Option<String>,
    class: Option<ElementClass>,
}

type Said = (Option<String>, String, String, bool);

/// A class: every property it has or inherits, with the class each comes from; what it extends and
/// refers to; what extends it and refers to it.
#[allow(clippy::too_many_arguments)]
fn class(
    project: &Project,
    kernel: &mut Kernel,
    id: &str,
    whole: &Whole,
    node: &Node,
    of_it: &[Said],
    to_it: &HashMap<(String, String), Option<String>>,
    parts: &mut Parts,
    link: &dyn Fn(&str, &str, &Option<String>) -> Linked,
) -> Result<Told, Error> {
    let graph = &whole.graph;
    let by_id: HashMap<&str, &Node> = graph
        .things()
        .into_iter()
        .map(|thing| (thing.id.as_str(), thing))
        .collect();
    // Which file gives each class each property, and what the property is for.
    let mut shapes: HashMap<(String, String), (Option<String>, Option<String>)> = HashMap::new();
    for row in kernel.select(true, id, SHAPES)?.rows {
        let mut cells = row.into_iter();
        let (Some(Some(part)), Some(Some(class)), Some(Some(property))) =
            (cells.next(), cells.next(), cells.next())
        else {
            continue;
        };
        shapes.insert(
            (class, short(&property).to_string()),
            (parts.file(project, kernel, &part), cells.next().flatten()),
        );
    }
    // Its own properties, then each ancestor's, nearest first; a loop of parents is walked once.
    let parents = |class: &str| {
        graph
            .links
            .iter()
            .filter(|link| link.kind == LinkKind::Extends && link.from == class)
            .map(|link| link.to.clone())
            .collect::<Vec<_>>()
    };
    let (mut seen, mut queue, mut properties) = (
        HashSet::new(),
        std::collections::VecDeque::from([node.id.clone()]),
        Vec::new(),
    );
    while let Some(at) = queue.pop_front() {
        if !seen.insert(at.clone()) {
            continue;
        }
        if let Some(found) = by_id.get(at.as_str()) {
            for row in &found.rows {
                let (file, about) = shapes
                    .get(&(at.clone(), row.name.clone()))
                    .cloned()
                    .unwrap_or_default();
                let to = row.to.as_ref().map(|to| {
                    let label = by_id.get(to.as_str()).map(|class| class.label.clone());
                    RefersTo {
                        id: to.clone(),
                        label: label.unwrap_or_else(|| short(to).to_string()),
                    }
                });
                properties.push(Property {
                    name: row.name.clone(),
                    value: row.value.clone(),
                    note: row.many.then_some("any number"),
                    about,
                    from: (at != node.id).then(|| found.label.clone()),
                    to,
                    source: Source::common(file),
                });
            }
        }
        queue.extend(parents(&at));
    }
    let subclass = "subClassOf";
    let named = |l: &bench_view::Link, extends: &str| {
        if l.kind == LinkKind::Extends {
            extends.to_string()
        } else {
            l.label.clone().unwrap_or_default()
        }
    };
    let out: Vec<Linked> = graph
        .links
        .iter()
        .filter(|l| l.from == node.id)
        .map(|l| {
            let file = if l.kind == LinkKind::Extends {
                of_it
                    .iter()
                    .find(|(_, p, o, _)| short(p) == subclass && *o == l.to)
                    .and_then(|(file, ..)| file.clone())
            } else {
                shapes
                    .get(&(node.id.clone(), l.label.clone().unwrap_or_default()))
                    .and_then(|(file, _)| file.clone())
            };
            link(&named(l, "extends"), &l.to, &file)
        })
        .collect();
    let into: Vec<Linked> = graph
        .links
        .iter()
        .filter(|l| l.to == node.id)
        .map(|l| {
            let file = if l.kind == LinkKind::Extends {
                to_it
                    .get(&(l.from.clone(), subclass.to_string()))
                    .cloned()
                    .flatten()
            } else {
                shapes
                    .get(&(l.from.clone(), l.label.clone().unwrap_or_default()))
                    .and_then(|(file, _)| file.clone())
            };
            link(&named(l, "extended by"), &l.from, &file)
        })
        .collect();
    let about = of_it
        .iter()
        .find(|(_, property, ..)| property == COMMENT)
        .map(|(_, _, comment, _)| comment.clone());
    Ok(Told {
        properties,
        out,
        into,
        about,
        class: None,
    })
}
