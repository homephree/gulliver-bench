//! Everything in a target, before a view chooses among it: the view data every view starts from.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use bench_view::{Graph, Link, LinkKind, Node, Row};
use std::collections::{BTreeMap, HashMap};

/// Everything in a target, before a view chooses among it: every thing as a box at the top, with
/// its rows, and every link.
pub struct Whole {
    /// Every thing and every link.
    pub graph: Graph,
    /// Which package each thing is in, by the thing's id. One with none is not listed.
    pub package: HashMap<String, String>,
    /// Each thing's name in full, by its id, where a box's label had to be cut short to fit.
    pub name: HashMap<String, String>,
}

/// Every property a schema's classes are given, with its range and whether it may hold several.
const PROPERTIES: &str = "SELECT ?class ?p ?range ?dt ?max \
    WHERE { ?s sh:targetClass ?class ; sh:property ?ps . ?ps sh:path ?p . \
    OPTIONAL { ?ps sh:class ?range } OPTIONAL { ?ps sh:datatype ?dt } \
    OPTIONAL { ?ps sh:maxCount ?max } } ORDER BY ?class ?p";
/// The package of each class a model's elements are of.
const PACKAGES: &str = "SELECT ?class ?package WHERE { ?class gul:package ?package }";

/// How much of a model's words is kept: a box has room for so much, and a page of text for all.
#[derive(Debug, Clone, Copy)]
pub struct Fit {
    /// The most characters of an element's name.
    name: usize,
    /// The most characters of a property's values.
    value: usize,
}

impl Fit {
    /// What fits a box of a picture.
    pub const BOX: Fit = Fit {
        name: 44,
        value: 48,
    };
    /// Every word, however many.
    pub const ALL: Fit = Fit {
        name: usize::MAX,
        value: usize::MAX,
    };
}

/// Cuts text to at most `most` characters, with a mark where it was cut.
fn clip(text: &str, most: usize) -> String {
    if text.chars().count() > most {
        format!("{}…", text.chars().take(most).collect::<String>())
    } else {
        text.to_string()
    }
}
/// What a schema's classes declare.
#[derive(Default)]
struct Declared {
    /// Each class's properties, as the rows of its box.
    rows: BTreeMap<String, Vec<Row>>,
    /// A link for each property that holds another class.
    links: Vec<Link>,
}

/// Reads what a schema's classes declare.
fn declared(kernel: &mut Kernel, target: &Target) -> Result<Declared, Error> {
    let Declared {
        mut rows,
        mut links,
    } = Declared::default();
    for cells in kernel.select(target, PROPERTIES)?.rows {
        let cell = |at: usize| {
            cells
                .get(at)
                .and_then(|cell| cell.as_deref())
                .unwrap_or_default()
        };
        let (class, property, range, datatype, max) = (cell(0), cell(1), cell(2), cell(3), cell(4));
        if short(property) == "type" {
            continue;
        }
        let to = (!range.is_empty()).then(|| range.to_string());
        let named = if range.is_empty() {
            short(datatype)
        } else {
            short(range)
        };
        rows.entry(class.to_string()).or_default().push(Row {
            name: short(property).to_string(),
            value: named.to_string(),
            to: to.clone(),
            many: max != "1",
        });
        if let Some(to) = to {
            links.push(Link {
                kind: LinkKind::Reference,
                from: class.to_string(),
                to,
                label: Some(short(property).to_string()),
                from_row: true,
                mark: None,
                back: false,
            });
        }
    }
    Ok(Declared { rows, links })
}

/// A schema: its classes, each with its properties, and the links between them.
fn schema(kernel: &mut Kernel, target: &Target) -> Result<Whole, Error> {
    let seen = kernel.view(target)?;
    let Declared {
        mut rows,
        mut links,
    } = declared(kernel, target)?;
    let mut package = HashMap::new();
    let mut nodes = Vec::new();
    for thing in seen.things {
        // Gulliver puts a class's package where a type would be, and "Class" when it has none.
        if thing.kind != "Class" {
            package.insert(thing.id.clone(), thing.kind);
        }
        nodes.push(Node {
            rows: rows.remove(&thing.id).unwrap_or_default(),
            id: thing.id,
            label: thing.label,
            ..Default::default()
        });
    }
    for link in seen.links {
        let (kind, label) = if link.name == "extends" {
            (LinkKind::Extends, None)
        } else {
            (LinkKind::Relationship, Some(short(&link.name).to_string()))
        };
        links.push(Link {
            kind,
            from: link.from,
            to: link.to,
            label,
            from_row: false,
            mark: None,
            back: false,
        });
    }
    Ok(Whole {
        graph: Graph {
            title: target.id.clone(),
            nodes,
            links,
        },
        package,
        name: HashMap::new(),
    })
}

/// A model: its elements, named by `name` where they have that property, their other literal
/// properties as rows, and their links. An element's package is its class's.
fn model(kernel: &mut Kernel, target: &Target, name: &str, fit: Fit) -> Result<Whole, Error> {
    let seen = kernel.view(target)?;
    let of_class: HashMap<String, String> = kernel
        .select(target, PACKAGES)?
        .rows
        .into_iter()
        .filter_map(|row| Some((row.first()?.clone()?, row.get(1)?.clone()?)))
        .collect();
    let (mut package, mut names) = (HashMap::new(), HashMap::new());
    let mut nodes = Vec::new();
    for thing in seen.things {
        if let Some(found) = of_class.get(&thing.kind) {
            package.insert(thing.id.clone(), found.clone());
        }
        let full = thing.details.get(name).and_then(|values| values.first());
        let label = full
            .map(|name| clip(name, fit.name))
            .unwrap_or_else(|| short(&thing.id).to_string());
        if let Some(full) = full.filter(|full| **full != label) {
            names.insert(thing.id.clone(), full.clone());
        }
        let rows = thing
            .details
            .iter()
            .filter(|(key, _)| key.as_str() != name)
            .map(|(key, values)| Row {
                name: key.clone(),
                value: clip(&values.join("; "), fit.value),
                to: None,
                many: false,
            })
            .collect();
        nodes.push(Node {
            label,
            kind: Some(short(&thing.kind).to_string()),
            rows,
            id: thing.id,
            ..Default::default()
        });
    }
    let links = seen
        .links
        .into_iter()
        .map(|link| Link {
            kind: LinkKind::Reference,
            from: link.from,
            to: link.to,
            label: Some(short(&link.name).to_string()),
            from_row: false,
            mark: None,
            back: false,
        })
        .collect();
    Ok(Whole {
        graph: Graph {
            title: target.id.clone(),
            nodes,
            links,
        },
        package,
        name: names,
    })
}

/// Reads everything in a target. `name` is the property that is a model's elements' name.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when Gulliver
/// cannot read it.
pub fn whole(kernel: &mut Kernel, target: &Target, name: &str) -> Result<Whole, Error> {
    fitted(kernel, target, name, Fit::BOX)
}

/// Reads everything in a target, keeping as much of a model's words as `fit` says.
///
/// # Errors
///
/// As [`whole()`].
pub fn fitted(kernel: &mut Kernel, target: &Target, name: &str, fit: Fit) -> Result<Whole, Error> {
    match target.kind {
        Kind::Schema => schema(kernel, target),
        Kind::Model => model(kernel, target, name, fit),
    }
}

/// Reads everything in a target with every word kept and each element named by its `name`: what
/// the text and the tables are made from, and what two versions are compared by.
///
/// # Errors
///
/// As [`whole()`].
pub fn in_full(kernel: &mut Kernel, target: &Target) -> Result<Whole, Error> {
    fitted(kernel, target, "name", Fit::ALL)
}

/// Finds the thing a person means by `said`: its id in full, the last part of its id, or its name.
pub fn named<'a>(graph: &'a Graph, said: &str) -> Option<&'a Node> {
    let things = graph.things();
    things
        .iter()
        .find(|node| node.id == said)
        .or_else(|| things.iter().find(|node| short(&node.id) == said))
        .or_else(|| things.iter().find(|node| node.label == said))
        .copied()
}
