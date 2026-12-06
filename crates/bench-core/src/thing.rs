//! One thing, as the properties pane shows it (DESIGN.md §5.4): what it is, its properties with the
//! file that says each, and its links out and in, each of them another thing to select.
//!
//! The page asks this for whatever is selected and draws the answer as it comes: a class and an
//! element answer in the same shape. Where a thing is said is always `common` at this step; a
//! variant and a person's own changes come with B2.

use crate::kernel::{Kernel, short};
use crate::library::{self, Parts};
use crate::project::Project;
use crate::views::{self, Whole};
use bench_view::{LinkKind, Node};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};

const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const COMMENT: &str = "http://www.w3.org/2000/01/rdf-schema#comment";
/// Every property a schema's classes are given, with the file that says it and what it is for.
const SHAPES: &str = "SELECT ?g ?class ?p ?about WHERE { GRAPH ?g { ?s sh:targetClass ?class ; \
    sh:property ?ps . ?ps sh:path ?p . OPTIONAL { ?ps sh:description ?about } } }";

/// An IRI as a query writes it. Ids come from Gulliver, but nothing that could close the brackets
/// goes into a query.
fn written(iri: &str) -> Result<String, String> {
    if iri.is_empty()
        || iri.chars().any(|c| {
            c.is_whitespace() || matches!(c, '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`' | '\\')
        })
    {
        return Err(format!(
            "`{iri}` cannot be asked about: it is not written as an id"
        ));
    }
    Ok(format!("<{iri}>"))
}

/// What a file's place is: common's, a shared variant's, or the person's own. At this step, always
/// common's.
fn place(file: &Option<String>) -> Value {
    json!({ "file": file, "where": file.as_ref().map(|_| "common") })
}

/// One thing of a target. `said` is its id in full, the last part of its id, or its name.
pub fn thing(
    project: &Project,
    kernel: &mut Kernel,
    target: &str,
    said: &str,
) -> Result<Value, String> {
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
        return Err(format!(
            "`{said}` is not in {target}. `contents` lists what is, by package; a thing is named \
             by its id, the last part of its id, or its name."
        ));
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
    // Another thing, as a link names it: enough to show it and to select it.
    let other = |thing: &str| {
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
        json!({
            "id": thing,
            "label": label.unwrap_or_else(|| short(thing).to_string()),
            "kind": kind,
        })
    };
    let link = |name: &str, thing: &str, file: &Option<String>| {
        let mut row = other(thing);
        row["name"] = json!(name);
        row["file"] = place(file)["file"].clone();
        row["where"] = place(file)["where"].clone();
        row
    };
    let said_of = |property: &str, value: &str| {
        of_it
            .iter()
            .find(|(_, p, o, _)| short(p) == property && o == value)
            .and_then(|(file, ..)| file.clone())
    };

    let (properties, out, into, about, class) = if of_schema {
        class(
            project, kernel, id, &whole, node, &of_it, &to_it, &mut parts, &link,
        )?
    } else {
        // An element: its literal properties, its name and description first; its links are the
        // model's links.
        let mut properties: Vec<(u8, String, Value)> = of_it
            .iter()
            .filter(|(_, property, _, literal)| *literal && property != TYPE)
            .map(|(file, property, value, _)| {
                let name = short(property).to_string();
                let first = match name.as_str() {
                    "name" => 0,
                    "description" => 1,
                    _ => 2,
                };
                let mut row = place(file);
                row["name"] = json!(name);
                row["value"] = json!(value);
                (first, name, row)
            })
            .collect();
        properties.sort_by(|a, b| {
            (a.0, &a.1, a.2["value"].as_str()).cmp(&(b.0, &b.1, b.2["value"].as_str()))
        });
        let out: Vec<Value> = whole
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
        let into: Vec<Value> = whole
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
                let listing = kernel.listing()?;
                let schemas: Vec<String> = listing["ids"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|listed| listed["kind"] == "model" && listed["id"] == id)
                    .flat_map(|listed| listed["schemas"].as_array().cloned().unwrap_or_default())
                    .filter_map(|schema| schema.as_str().map(str::to_string))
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
                json!({
                    "id": class_iri,
                    "name": short(&class_iri),
                    "target": home.map(|schema| format!("schema:@{schema}")),
                })
            }
            None => Value::Null,
        };
        (
            properties
                .into_iter()
                .map(|(_, _, row)| row)
                .collect::<Vec<_>>(),
            out,
            into,
            None,
            class,
        )
    };
    Ok(json!({
        "target": target,
        "kind": if of_schema { "class" } else { "element" },
        "id": node.id,
        "short": short(&node.id),
        "name": whole.name.get(&node.id).unwrap_or(&node.label),
        "class": class,
        "package": package(&node.id),
        "about": about,
        "files": files,
        "properties": properties,
        "out": out,
        "in": into,
        "around": if of_schema { "around" } else { "neighbourhood" },
    }))
}

type Told = (Vec<Value>, Vec<Value>, Vec<Value>, Option<String>, Value);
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
    link: &dyn Fn(&str, &str, &Option<String>) -> Value,
) -> Result<Told, String> {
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
                let mut told = place(&file);
                told["name"] = json!(row.name);
                told["value"] = json!(row.value);
                told["note"] = json!(row.many.then_some("any number"));
                told["about"] = json!(about);
                told["from"] = json!((at != node.id).then(|| found.label.clone()));
                let to = row.to.as_ref().map(|to| {
                    let label = by_id.get(to.as_str()).map(|class| class.label.clone());
                    json!({ "id": to, "label": label.unwrap_or_else(|| short(to).to_string()) })
                });
                told["to"] = json!(to);
                properties.push(told);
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
    let out: Vec<Value> = graph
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
    let into: Vec<Value> = graph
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
    Ok((properties, out, into, about, Value::Null))
}
