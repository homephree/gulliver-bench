//! The resolve step of a view (DESIGN.md §5.1): a target and a kind of view give view data, which
//! `bench-view` places and draws. Brought across from Gulliver Expert's `views.rs`, with grouping
//! by package added (§5.3). The catalogue (§5.2), less the text view, which is B6:
//!
//! | view | of | what |
//! |---|---|---|
//! | `class-map` | schema | classes with their properties; a reference leaves from its row |
//! | `inheritance` | schema | `extends` only |
//! | `around` | schema | one class and what it refers to and is referred to by, to a depth |
//! | `usage` | schema | each class with how many elements the models hold of it; the unused drawn pale |
//! | `flow` | model | elements and their links |
//! | `map` | model | elements in the bands of the project's legend |
//! | `containment` | model | elements nested by one chosen link |
//! | `neighbourhood` | model | one element outwards, to a depth |
//! | `trace` | model | every path from one element to another, or everything downstream of one |
//! | `overview` | both | everything as tiles, packed |
//! | `matrix` | both | which of these link to which of those: a grid, not a picture |
//!
//! The catalogue is data (`VIEWS`, `CONTROLS`): the page draws its selectors from what `views`
//! answers and holds no list of its own.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::legend::Legend;
use crate::library::{self, Kind, NO_PACKAGE};
use crate::project::Project;
use bench_view::draw::TONES;
use bench_view::{Graph, Link, LinkKind, Node, Options, Placed, Row, Shape};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use ts_rs::TS;

/// The tone of a container whose things are not all one colour.
const PLAIN: usize = 7;

/// Where a view starts one of its controls, until the person says otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(untagged)]
#[ts(export_to = "answers.ts")]
pub enum Start {
    /// For a control that is on or off: which.
    Tick(bool),
    /// For a control that is one of several: the value of the choice.
    Is(&'static str),
}

const ON: Start = Start::Tick(true);
const OFF: Start = Start::Tick(false);

/// One row of the catalogue.
pub struct View {
    pub name: &'static str,
    pub title: &'static str,
    pub schema: bool,
    pub model: bool,
    pub about: &'static str,
    /// It starts from one chosen thing.
    pub focus: bool,
    /// It is a grid of words, not a picture.
    pub grid: bool,
    /// The controls it listens to, and where each starts.
    pub controls: &'static [(&'static str, Start)],
}

/// Something a person can set about a picture. With `choices` it is one of several; with none, and
/// not `asked`, it is on or off; `asked` means the choices come with the picture, because they
/// depend on what is in it.
pub struct Control {
    pub name: &'static str,
    pub title: &'static str,
    pub choices: &'static [(&'static str, &'static str)],
    pub asked: bool,
}

pub const CONTROLS: &[Control] = &[
    Control {
        name: "group",
        title: "Group by",
        choices: &[("package", "Package"), ("class", "Class"), ("", "Nothing")],
        asked: false,
    },
    Control {
        name: "colour",
        title: "Colour by",
        choices: &[("", "Package or class"), ("file", "The file that says it")],
        asked: false,
    },
    Control {
        name: "nest",
        title: "Nest by",
        choices: &[("", "Nothing")],
        asked: true,
    },
    Control {
        name: "to",
        title: "To",
        choices: &[("", "Everything downstream")],
        asked: true,
    },
    Control {
        name: "depth",
        title: "Reach",
        choices: &[("1", "1 step"), ("2", "2 steps"), ("3", "3 steps")],
        asked: false,
    },
    Control {
        name: "layout",
        title: "Layout",
        choices: &[
            ("layered", "Layered"),
            ("mrtree", "Tree"),
            ("rectpacking", "Packed"),
            ("stress", "Stress"),
            ("force", "Force"),
        ],
        asked: false,
    },
    Control {
        name: "direction",
        title: "Direction",
        choices: &[("RIGHT", "Across"), ("DOWN", "Down")],
        asked: false,
    },
    Control {
        name: "properties",
        title: "Properties",
        choices: &[],
        asked: false,
    },
    Control {
        name: "links",
        title: "Links",
        choices: &[],
        asked: false,
    },
    Control {
        name: "extends",
        title: "Extends",
        choices: &[],
        asked: false,
    },
    Control {
        name: "names",
        title: "Link names",
        choices: &[],
        asked: false,
    },
];

use Start::Is;

pub const VIEWS: &[View] = &[
    View {
        name: "class-map",
        title: "Class map",
        schema: true,
        model: false,
        about: "Classes as boxes with their properties, and the links between them.",
        focus: false,
        grid: false,
        controls: &[
            ("group", Is("package")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("DOWN")),
            ("properties", ON),
            ("links", ON),
            ("extends", OFF),
            ("names", ON),
        ],
    },
    View {
        name: "inheritance",
        title: "Inheritance",
        schema: true,
        model: false,
        about: "Which class is a kind of which.",
        focus: false,
        grid: false,
        controls: &[
            ("group", Is("")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("RIGHT")),
        ],
    },
    View {
        name: "around",
        title: "Around a class",
        schema: true,
        model: false,
        about: "One class, what it refers to and what refers to it.",
        focus: true,
        grid: false,
        controls: &[
            ("depth", Is("1")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("RIGHT")),
            ("properties", ON),
            ("links", ON),
            ("names", ON),
        ],
    },
    View {
        name: "usage",
        title: "Usage",
        schema: true,
        model: false,
        about: "Each class with how many elements the models hold of it, and each property with \
                how many values. What nothing uses is drawn pale.",
        focus: false,
        grid: false,
        controls: &[
            ("group", Is("package")),
            ("layout", Is("layered")),
            ("direction", Is("DOWN")),
            ("properties", ON),
            ("links", ON),
            ("names", ON),
        ],
    },
    View {
        name: "flow",
        title: "Flow",
        schema: false,
        model: true,
        about: "Elements along the direction of their links.",
        focus: false,
        grid: false,
        controls: &[
            ("group", Is("package")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("DOWN")),
            ("properties", OFF),
            ("links", ON),
            ("names", ON),
        ],
    },
    View {
        name: "map",
        title: "Map",
        schema: false,
        model: true,
        about: "Elements in bands a room can read, top to bottom. The project's legend says which \
                class sits in which band.",
        focus: false,
        grid: false,
        controls: &[("names", ON)],
    },
    View {
        name: "containment",
        title: "Containment",
        schema: false,
        model: true,
        about: "Elements nested by one link: what the link joins is drawn one inside the other.",
        focus: false,
        grid: false,
        controls: &[
            ("nest", Is("")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("RIGHT")),
            ("properties", OFF),
            ("links", ON),
            ("names", ON),
        ],
    },
    View {
        name: "neighbourhood",
        title: "Neighbourhood",
        schema: false,
        model: true,
        about: "One element and what is linked to it, a step at a time.",
        focus: true,
        grid: false,
        controls: &[
            ("depth", Is("1")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("RIGHT")),
            ("properties", ON),
            ("names", ON),
        ],
    },
    View {
        name: "trace",
        title: "Trace",
        schema: false,
        model: true,
        about: "Every path from one element to another along the links, or everything downstream \
                of one.",
        focus: true,
        grid: false,
        controls: &[
            ("to", Is("")),
            ("colour", Is("")),
            ("layout", Is("layered")),
            ("direction", Is("RIGHT")),
            ("properties", OFF),
            ("names", ON),
        ],
    },
    View {
        name: "overview",
        title: "Overview",
        schema: true,
        model: true,
        about: "Everything as tiles, to find a way into something large.",
        focus: false,
        grid: false,
        controls: &[("group", Is("package")), ("colour", Is(""))],
    },
    View {
        name: "matrix",
        title: "Matrix",
        schema: true,
        model: true,
        about: "Which of these link to which of those, as a grid.",
        focus: false,
        grid: true,
        controls: &[],
    },
];

/// The views there are of one kind of target, in the catalogue's order.
fn of_kind(schema: bool) -> impl Iterator<Item = &'static View> {
    VIEWS
        .iter()
        .filter(move |view| if schema { view.schema } else { view.model })
}

/// Finds a view of one kind of target by its name.
fn find(schema: bool, name: &str) -> Result<&'static View, Error> {
    of_kind(schema)
        .find(|view| view.name == name)
        .ok_or_else(|| {
            let known: Vec<&str> = of_kind(schema).map(|view| view.name).collect();
            Error::NotFound(format!(
                "there is no view called `{name}` of a {}. The views of one: {}.",
                Kind::of(schema),
                known.join(", ")
            ))
        })
}

/// What `views` answers: the views there are of one target, each with what a person can set about
/// it. The page draws its selectors from this, and holds no list of its own.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Catalogue {
    /// The target that was asked about.
    pub target: String,
    pub kind: Kind,
    /// The views of a target of this kind. The first is the one a target opens in.
    pub views: Vec<CatalogueView>,
}

/// One view a target can be shown in.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct CatalogueView {
    /// What `view` takes as its `view`.
    pub name: &'static str,
    pub title: &'static str,
    /// What the view shows, as a sentence.
    pub about: &'static str,
    /// Whether it starts from one chosen thing, given to `view` as `focus`.
    pub focus: bool,
    /// Whether it is a grid of words, not a picture.
    pub grid: bool,
    /// What a person can set about it.
    pub controls: Vec<CatalogueControl>,
}

/// One thing a person can set about a view.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct CatalogueControl {
    /// The argument of `view` that it sets.
    pub name: &'static str,
    pub title: &'static str,
    /// What it can be set to. A control that is on or off has none.
    pub choices: Vec<Choice>,
    /// Whether it is on or off.
    pub tick: bool,
    /// Whether more choices come with the picture, because they depend on what is in it.
    pub asked: bool,
    /// Where the view starts it.
    pub starts: Start,
}

/// One value a control can be set to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Choice {
    /// What `view` takes.
    pub value: String,
    /// What a person reads.
    pub title: String,
}

/// Lists the views there are of one target: each view with its controls, each control with its
/// choices and where it starts.
///
/// # Errors
///
/// [`Error::Invalid`] when `target` is not written as a target.
pub fn catalogue(target: &str) -> Result<Catalogue, Error> {
    let (schema, _) = library::target(target)?;
    let views = of_kind(schema)
        .map(|view| CatalogueView {
            name: view.name,
            title: view.title,
            about: view.about,
            focus: view.focus,
            grid: view.grid,
            controls: view
                .controls
                .iter()
                .filter_map(|(name, starts)| offered(schema, name, *starts))
                .collect(),
        })
        .collect();
    Ok(Catalogue {
        target: target.to_string(),
        kind: Kind::of(schema),
        views,
    })
}

/// Describes one control as a view of a schema, or of a model, offers it. `None` when the table of
/// controls has none of that name.
fn offered(schema: bool, name: &str, starts: Start) -> Option<CatalogueControl> {
    let control = CONTROLS.iter().find(|control| control.name == name)?;
    // A schema has no classes of elements to group by.
    let choices = control
        .choices
        .iter()
        .filter(|(value, _)| !(schema && name == "group" && *value == "class"))
        .map(|(value, title)| Choice {
            value: value.to_string(),
            title: title.to_string(),
        })
        .collect();
    Some(CatalogueControl {
        name: control.name,
        title: control.title,
        choices,
        tick: control.choices.is_empty(),
        asked: control.asked,
        starts,
    })
}

/// What is asked for: a target, a view of it, and whatever the person has set. What they have not
/// set is where the view starts.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Ask {
    pub target: String,
    pub view: Option<String>,
    /// The thing a view starts from: its id in full, the last part of its id, or its name.
    pub focus: Option<String>,
    pub to: Option<String>,
    /// A number, or a number written as text (a selector's value).
    pub depth: Option<Value>,
    pub group: Option<String>,
    pub nest: Option<String>,
    pub colour: Option<String>,
    /// Containers drawn shut, as one box.
    pub shut: Vec<String>,
    pub properties: Option<bool>,
    pub links: Option<bool>,
    pub extends: Option<bool>,
    pub names: Option<bool>,
    pub layout: Option<String>,
    pub direction: Option<String>,
}

/// An ask with every control settled: what was said, or where the view starts.
struct Set<'a> {
    view: &'static View,
    ask: &'a Ask,
}

impl Set<'_> {
    fn start(&self, name: &str) -> Option<Start> {
        self.view
            .controls
            .iter()
            .find(|(control, _)| *control == name)
            .map(|(_, start)| *start)
    }

    /// A control that is one of several. A view that does not listen to it has it empty.
    fn choice(&self, name: &str, said: &Option<String>) -> Result<String, Error> {
        let Some(start) = self.start(name) else {
            return Ok(String::new());
        };
        let value = match (said, start) {
            (Some(said), _) => said.clone(),
            (None, Is(value)) => value.to_string(),
            (None, Start::Tick(_)) => String::new(),
        };
        let control = CONTROLS.iter().find(|control| control.name == name);
        if let Some(control) = control.filter(|control| !control.asked)
            && !control.choices.iter().any(|(known, _)| *known == value)
        {
            let known: Vec<String> = control
                .choices
                .iter()
                .map(|(value, title)| format!("`{value}` ({title})"))
                .collect();
            return Err(Error::Invalid(format!(
                "`{name}` cannot be `{value}`. It is one of: {}.",
                known.join(", ")
            )));
        }
        Ok(value)
    }

    /// A control that is on or off. A view that does not listen to it has it at `otherwise`.
    fn tick(&self, name: &str, said: Option<bool>, otherwise: bool) -> bool {
        match (self.start(name), said) {
            (None, _) => otherwise,
            (Some(_), Some(said)) => said,
            (Some(Start::Tick(on)), None) => on,
            (Some(Is(_)), None) => false,
        }
    }

    fn depth(&self) -> usize {
        let said = self.ask.depth.as_ref().and_then(|depth| {
            depth
                .as_u64()
                .or_else(|| depth.as_str().and_then(|text| text.parse().ok()))
        });
        said.unwrap_or(1).clamp(1, 6) as usize
    }
}

/// Everything in a target, before a view chooses among it: every thing as a box at the top, with
/// its rows, and every link. `package` says which package each thing is in; one with none is not
/// listed. `name` is each thing's name in full, where a box's label had to be cut short to fit.
pub struct Whole {
    pub schema: bool,
    pub graph: Graph,
    pub package: HashMap<String, String>,
    pub name: HashMap<String, String>,
}

const PROPERTIES: &str = "SELECT ?class ?p ?range ?dt ?max \
    WHERE { ?s sh:targetClass ?class ; sh:property ?ps . ?ps sh:path ?p . \
    OPTIONAL { ?ps sh:class ?range } OPTIONAL { ?ps sh:datatype ?dt } \
    OPTIONAL { ?ps sh:maxCount ?max } } ORDER BY ?class ?p";
const PACKAGES: &str = "SELECT ?class ?package WHERE { ?class gul:package ?package }";

fn clip(text: &str, most: usize) -> String {
    if text.chars().count() > most {
        format!("{}…", text.chars().take(most).collect::<String>())
    } else {
        text.to_string()
    }
}

/// A schema: its classes, each with its properties, and the links between them.
fn schema(kernel: &mut Kernel, id: &str) -> Result<Whole, Error> {
    let seen = kernel.view(true, id)?;
    let mut rows: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    let mut links = Vec::new();
    for cells in kernel.select(true, id, PROPERTIES)?.rows {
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
        schema: true,
        graph: Graph {
            title: id.to_string(),
            nodes,
            links,
        },
        package,
        name: HashMap::new(),
    })
}

/// A model: its elements, named by `name` where they have that property, their other literal
/// properties as rows, and their links. An element's package is its class's.
fn model(kernel: &mut Kernel, id: &str, name: &str) -> Result<Whole, Error> {
    let seen = kernel.view(false, id)?;
    let of_class: HashMap<String, String> = kernel
        .select(false, id, PACKAGES)?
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
            .map(|name| clip(name, 44))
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
                value: clip(&values.join("; "), 48),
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
        schema: false,
        graph: Graph {
            title: id.to_string(),
            nodes,
            links,
        },
        package,
        name: names,
    })
}

/// Everything in a target. `name` is the property that is a model's things' name.
pub fn whole(kernel: &mut Kernel, target: &str, name: &str) -> Result<Whole, Error> {
    let (of_schema, id) = library::target(target)?;
    if of_schema {
        schema(kernel, id)
    } else {
        model(kernel, id, name)
    }
}

/// The thing a person means by `said`: its id in full, the last part of its id, or its name.
pub fn named<'a>(graph: &'a Graph, said: &str) -> Option<&'a Node> {
    let things = graph.things();
    things
        .iter()
        .find(|node| node.id == said)
        .or_else(|| things.iter().find(|node| short(&node.id) == said))
        .or_else(|| things.iter().find(|node| node.label == said))
        .copied()
}

/// Every thing out of its container: one flat list.
pub fn flat(graph: Graph) -> Graph {
    fn out(node: Node, into: &mut Vec<Node>) {
        let Node { children, .. } = node.clone();
        if !node.grouping {
            into.push(Node {
                children: Vec::new(),
                ..node
            });
        }
        children.into_iter().for_each(|child| out(child, into));
    }
    let mut nodes = Vec::new();
    graph
        .nodes
        .into_iter()
        .for_each(|node| out(node, &mut nodes));
    Graph { nodes, ..graph }
}

/// One thing and what is within `depth` links of it, either way along the links that `follow`
/// allows.
pub fn around(
    graph: Graph,
    focus: &str,
    depth: usize,
    follow: &dyn Fn(&Link) -> bool,
) -> Result<Graph, Error> {
    let graph = flat(graph);
    let Some(start) = named(&graph, focus).map(|node| node.id.clone()) else {
        return Err(Error::NotFound(format!("`{focus}` is not in this view")));
    };
    let mut kept: HashSet<String> = HashSet::from([start.clone()]);
    let mut edge = vec![start];
    for _ in 0..depth {
        let mut next = Vec::new();
        for link in graph.links.iter().filter(|link| follow(link)) {
            for (here, there) in [(&link.from, &link.to), (&link.to, &link.from)] {
                if edge.contains(here) && kept.insert(there.clone()) {
                    next.push(there.clone());
                }
            }
        }
        edge = next;
    }
    Ok(Graph {
        nodes: graph
            .nodes
            .into_iter()
            .filter(|node| kept.contains(&node.id))
            .collect(),
        ..graph
    })
}

/// What can be reached from `from` along the links, forwards.
fn downstream(graph: &Graph, from: &str, forward: bool) -> HashSet<String> {
    let mut seen: HashSet<String> = HashSet::from([from.to_string()]);
    let mut edge = vec![from.to_string()];
    while let Some(here) = edge.pop() {
        for link in &graph.links {
            let (a, b) = if forward {
                (&link.from, &link.to)
            } else {
                (&link.to, &link.from)
            };
            if *a == here && seen.insert(b.clone()) {
                edge.push(b.clone());
            }
        }
    }
    seen
}

/// What lies on a path along the links from `from` to `to`; with no `to`, everything that can be
/// reached from `from`. A link is kept when both its ends are.
pub fn traced(graph: Graph, from: &str, to: Option<&str>) -> Result<Graph, Error> {
    let graph = flat(graph);
    let find = |said: &str| {
        named(&graph, said)
            .map(|node| node.id.clone())
            .ok_or_else(|| Error::NotFound(format!("`{said}` is not in this view")))
    };
    let mut kept = downstream(&graph, &find(from)?, true);
    if let Some(to) = to {
        let back = downstream(&graph, &find(to)?, false);
        kept.retain(|id| back.contains(id));
        if kept.is_empty() {
            return Err(Error::NotFound(format!(
                "no path leads from {from} to {to} along the links of this model"
            )));
        }
    }
    let links = graph
        .links
        .into_iter()
        .filter(|link| kept.contains(&link.from) && kept.contains(&link.to))
        .collect();
    Ok(Graph {
        nodes: graph
            .nodes
            .into_iter()
            .filter(|node| kept.contains(&node.id))
            .collect(),
        links,
        ..graph
    })
}

/// A schema's classes with how much the models use them: each class with its count of elements,
/// each property with its count of values, and what nothing uses drawn pale. `classes` and
/// `properties` are counts by name.
pub fn used(
    mut graph: Graph,
    classes: &BTreeMap<String, usize>,
    properties: &BTreeMap<String, usize>,
) -> Graph {
    fn mark(
        node: &mut Node,
        classes: &BTreeMap<String, usize>,
        properties: &BTreeMap<String, usize>,
    ) {
        if !node.grouping {
            let count = classes.get(&node.id).copied().unwrap_or(0);
            node.kind = Some(if count == 1 {
                "1 element".into()
            } else {
                format!("{count} elements")
            });
            node.faded = count == 0;
            for row in &mut node.rows {
                let times = properties.get(&row.name).copied().unwrap_or(0);
                row.value = format!("{}  ×{times}", row.value);
            }
        }
        node.children
            .iter_mut()
            .for_each(|child| mark(child, classes, properties));
    }
    graph
        .nodes
        .iter_mut()
        .for_each(|node| mark(node, classes, properties));
    graph
}

const COUNT_ELEMENTS: &str =
    "SELECT ?t (COUNT(DISTINCT ?e) AS ?n) WHERE { ?e a ?t . ?t a rdfs:Class } GROUP BY ?t";
const COUNT_VALUES: &str = "SELECT ?p (COUNT(*) AS ?n) WHERE { ?e ?p ?o . FILTER(?p != rdf:type) \
    FILTER EXISTS { ?e a ?t . ?t a rdfs:Class } } GROUP BY ?p";

/// How much of a schema the models written in it use.
struct Usage {
    /// How many elements there are of each class, by the class's id.
    classes: BTreeMap<String, usize>,
    /// How many values there are of each property, by the property's short name.
    properties: BTreeMap<String, usize>,
}

/// How many elements of each class, and values of each property, the models written in a schema
/// hold.
fn usage(kernel: &mut Kernel, schema_id: &str) -> Result<Usage, Error> {
    let models: Vec<String> = kernel
        .listing()?
        .entries
        .into_iter()
        .filter(|listed| listed.kind == Kind::Model)
        .filter(|model| model.schemas.iter().any(|schema| schema == schema_id))
        .map(|model| model.id)
        .collect();
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    let mut properties: BTreeMap<String, usize> = BTreeMap::new();
    let counted = |row: &[Option<String>]| {
        Some((
            row.first()?.clone()?,
            row.get(1)?.as_deref()?.parse::<usize>().ok()?,
        ))
    };
    for model in &models {
        // A model that cannot be read is counted as holding nothing; the library says which those
        // are.
        for (class, count) in kernel
            .select(false, model, COUNT_ELEMENTS)
            .map(|table| table.rows)
            .unwrap_or_default()
            .iter()
            .filter_map(|row| counted(row))
        {
            *classes.entry(class).or_default() += count;
        }
        for (property, count) in kernel
            .select(false, model, COUNT_VALUES)
            .map(|table| table.rows)
            .unwrap_or_default()
            .iter()
            .filter_map(|row| counted(row))
        {
            *properties.entry(short(&property).to_string()).or_default() += count;
        }
    }
    Ok(Usage {
        classes,
        properties,
    })
}

/// The things at the top once every grouping is taken away. A thing keeps the things nested in it.
fn tops(nodes: Vec<Node>, into: &mut Vec<Node>) {
    for node in nodes {
        if node.grouping {
            tops(node.children, into)
        } else {
            into.push(node)
        }
    }
}

/// Things of one package together, in a container named for the package; those with none last,
/// under "No package".
pub fn by_package(graph: Graph, package: &HashMap<String, String>) -> Graph {
    let mut things = Vec::new();
    tops(graph.nodes, &mut things);
    let mut groups: BTreeMap<(bool, String), Vec<Node>> = BTreeMap::new();
    for node in things {
        let found = package.get(&node.id);
        groups
            .entry((
                found.is_none(),
                found.cloned().unwrap_or_else(|| NO_PACKAGE.to_string()),
            ))
            .or_default()
            .push(node);
    }
    let nodes = groups
        .into_iter()
        .map(|((_, label), children)| Node {
            id: format!("package::{label}"),
            label,
            children,
            grouping: true,
            ..Default::default()
        })
        .collect();
    Graph { nodes, ..graph }
}

/// Elements of one class together, in a container named for the class.
pub fn by_class(graph: Graph) -> Graph {
    let mut things = Vec::new();
    tops(graph.nodes, &mut things);
    let mut groups: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    for node in things {
        groups
            .entry(node.kind.clone().unwrap_or_default())
            .or_default()
            .push(node);
    }
    // The container says the class, so its members need not.
    let nodes = groups
        .into_iter()
        .map(|(kind, members)| Node {
            id: format!("class::{kind}"),
            label: kind,
            children: members
                .into_iter()
                .map(|member| Node {
                    kind: None,
                    ..member
                })
                .collect(),
            grouping: true,
            ..Default::default()
        })
        .collect();
    Graph { nodes, ..graph }
}

/// Elements nested by one link: what `a --by--> b` joins is drawn as b inside a. An element reached
/// twice sits in the first that holds it and keeps its other links; a loop is not followed.
pub fn contained(graph: Graph, by: &str) -> Graph {
    let graph = flat(graph);
    let mut inside: HashMap<String, String> = HashMap::new();
    let holds = |child: &str, parent: &str, inside: &HashMap<String, String>| {
        // Would putting `child` in `parent` make a loop?
        let mut at = Some(parent.to_string());
        while let Some(here) = at {
            if here == child {
                return true;
            }
            at = inside.get(&here).cloned();
        }
        false
    };
    let known: HashSet<&str> = graph.nodes.iter().map(|node| node.id.as_str()).collect();
    let mut nesting = BTreeSet::new();
    for (index, link) in graph.links.iter().enumerate() {
        if link.label.as_deref() == Some(by)
            && known.contains(link.from.as_str())
            && known.contains(link.to.as_str())
            && !inside.contains_key(&link.to)
            && !holds(&link.to, &link.from, &inside)
        {
            inside.insert(link.to.clone(), link.from.clone());
            nesting.insert(index);
        }
    }
    let mut children: HashMap<String, Vec<Node>> = HashMap::new();
    let mut top = Vec::new();
    for node in graph.nodes {
        match inside.get(&node.id) {
            Some(parent) => children.entry(parent.clone()).or_default().push(node),
            None => top.push(node),
        }
    }
    fn fill(mut node: Node, children: &mut HashMap<String, Vec<Node>>) -> Node {
        node.children = children
            .remove(&node.id)
            .unwrap_or_default()
            .into_iter()
            .map(|child| fill(child, children))
            .collect();
        node
    }
    let nodes = top
        .into_iter()
        .map(|node| fill(node, &mut children))
        .collect();
    let links = graph
        .links
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !nesting.contains(index))
        .map(|(_, link)| link)
        .collect();
    Graph {
        nodes,
        links,
        ..graph
    }
}

/// Shuts the named containers: each becomes one box that says how many it holds, and the links of
/// what was inside become the box's own, once each.
pub fn collapsed(graph: Graph, shut: &[String]) -> Graph {
    let mut stands_for: HashMap<String, String> = HashMap::new();
    fn close(node: Node, shut: &[String], stands_for: &mut HashMap<String, String>) -> Node {
        if !node.children.is_empty() && shut.contains(&node.id) {
            let mut count = 0;
            for child in &node.children {
                child.walk(&mut |inner| {
                    count += 1;
                    stands_for.insert(inner.id.clone(), node.id.clone());
                });
            }
            return Node {
                children: Vec::new(),
                rows: Vec::new(),
                holds: Some(count),
                ..node
            };
        }
        let children = node
            .children
            .clone()
            .into_iter()
            .map(|child| close(child, shut, stands_for))
            .collect();
        Node { children, ..node }
    }
    let nodes = graph
        .nodes
        .into_iter()
        .map(|node| close(node, shut, &mut stands_for))
        .collect();
    let mut seen = HashSet::new();
    let links = graph
        .links
        .into_iter()
        .filter_map(|link| {
            let moved = stands_for.contains_key(&link.from) || stands_for.contains_key(&link.to);
            if !moved {
                return Some(link);
            }
            let from = stands_for.get(&link.from).cloned().unwrap_or(link.from);
            let to = stands_for.get(&link.to).cloned().unwrap_or(link.to);
            let fresh = from != to
                && seen.insert((from.clone(), to.clone(), link.kind == LinkKind::Extends));
            fresh.then_some(Link {
                from,
                to,
                label: None,
                from_row: false,
                kind: link.kind,
                mark: link.mark,
                back: link.back,
            })
        })
        .collect();
    Graph {
        nodes,
        links,
        ..graph
    }
}

/// Gives every thing the tone `of` says, and every grouping the tone its things share, or a plain
/// one if they differ. The answer is the tones in use.
fn toned(graph: &mut Graph, of: &dyn Fn(&Node) -> usize) -> BTreeSet<usize> {
    fn paint(
        node: &mut Node,
        of: &dyn Fn(&Node) -> usize,
        seen: &mut BTreeSet<usize>,
    ) -> BTreeSet<usize> {
        let mut within = BTreeSet::new();
        for child in &mut node.children {
            within.extend(paint(child, of, seen));
        }
        if node.grouping {
            node.tone = if within.len() == 1 {
                *within.iter().next().unwrap_or(&PLAIN)
            } else {
                PLAIN
            };
        } else {
            node.tone = of(node);
            seen.insert(node.tone);
            within.insert(node.tone);
        }
        within
    }
    let mut seen = BTreeSet::new();
    for node in &mut graph.nodes {
        paint(node, of, &mut seen);
    }
    seen
}

/// Which file says each thing of a target: the last of its files to declare it. The files are given
/// as the project shows them, in the order Gulliver reads them.
fn said_in(
    project: &Project,
    kernel: &mut Kernel,
    target: &str,
) -> Result<(HashMap<String, usize>, Vec<String>), Error> {
    let (schema, id) = library::target(target)?;
    let table = kernel.select(
        schema,
        id,
        if schema {
            "SELECT ?thing ?g WHERE { GRAPH ?g { ?thing a rdfs:Class } }"
        } else {
            "SELECT ?thing ?g WHERE { GRAPH ?g { ?thing a ?class } }"
        },
    )?;
    let mut files: Vec<String> = Vec::new();
    let mut said: HashMap<String, usize> = HashMap::new();
    let mut parts = library::Parts::default();
    for row in table.rows {
        let (Some(Some(thing)), Some(Some(graph))) = (row.first(), row.get(1)) else {
            continue;
        };
        let Some(file) = parts.file(project, kernel, graph) else {
            continue;
        };
        let at = files
            .iter()
            .position(|known| *known == file)
            .unwrap_or_else(|| {
                files.push(file);
                files.len() - 1
            });
        said.insert(thing.clone(), at);
    }
    Ok((said, files))
}

/// A picture, placed and drawn, with what the page needs beside it.
pub struct Drawn {
    pub view: &'static View,
    pub title: String,
    /// The view data behind the picture, before anything was shut.
    pub graph: Graph,
    pub placed: Placed,
    pub svg: String,
    /// What the colours mean: the tone and its name.
    pub key: Vec<(usize, String)>,
    /// The choices of the controls that depend on what is in the picture.
    pub choices: BTreeMap<&'static str, Vec<Choice>>,
    /// The ids of the containers that may be shut.
    pub containers: Vec<String>,
    /// The ids of the boxes that are only groupings (a package, a class, a band), not things to
    /// select.
    pub groups: Vec<String>,
}

/// Resolves, lays out and draws one view.
///
/// # Errors
///
/// [`Error::Invalid`] when the view is a grid, a control is set to what it cannot be, or a view
/// that starts from one thing is given none; [`Error::NotFound`] when the target, the view or the
/// thing to start from is not there; [`Error::Project`] when Gulliver cannot read the target or a
/// map has no legend to go by.
pub fn draw(project: &Project, kernel: &mut Kernel, ask: &Ask) -> Result<Drawn, Error> {
    let (of_schema, id) = library::target(&ask.target)?;
    let view = match &ask.view {
        Some(name) => find(of_schema, name)?,
        None => of_kind(of_schema)
            .next()
            .ok_or_else(|| Error::Internal("there are no views".into()))?,
    };
    if view.grid {
        return Err(Error::Invalid(format!(
            "{} is a grid, not a picture. `view` answers it as rows and columns.",
            view.name
        )));
    }
    let set = Set { view, ask };
    let group = set.choice("group", &ask.group)?;
    if of_schema && group == "class" {
        return Err(Error::Invalid(
            "a schema's classes cannot be grouped by class. Group by `package`, or by nothing."
                .into(),
        ));
    }
    let colour = set.choice("colour", &ask.colour)?;
    let mut options = Options {
        rows: set.tick("properties", ask.properties, false),
        references: set.tick("links", ask.links, true),
        extends: set.tick("extends", ask.extends, false),
        labels: set.tick("names", ask.names, true),
        algorithm: set.choice("layout", &ask.layout)?,
        direction: set.choice("direction", &ask.direction)?,
        ..Default::default()
    };
    if options.algorithm.is_empty() {
        options.algorithm = "layered".into();
    }
    if options.direction.is_empty() {
        options.direction = "RIGHT".into();
    }
    let legend = if view.name == "map" {
        Some(Legend::of(project)?)
    } else {
        None
    };
    let Whole {
        graph: all,
        package,
        ..
    } = whole(
        kernel,
        &ask.target,
        legend
            .as_ref()
            .map(|legend| legend.name.as_str())
            .unwrap_or("name"),
    )?;
    let focus = ask.focus.as_deref().filter(|focus| !focus.is_empty());
    let choose = |what: &str| {
        Error::Invalid(format!(
            "{} starts from one {what}. Select one, then choose this view; or give its id as \
             `focus`.",
            view.title
        ))
    };
    let mut choices: BTreeMap<&'static str, Vec<Choice>> = BTreeMap::new();
    let mut key: Vec<(usize, String)> = Vec::new();
    let mut graph = match view.name {
        "class-map" => all,
        "inheritance" => {
            options.extends = true;
            options.references = false;
            options.rows = false;
            all
        }
        "around" => {
            options.extends = true;
            let wanted = options.references;
            around(
                all,
                focus.ok_or_else(|| choose("class"))?,
                set.depth(),
                &|link| link.kind == LinkKind::Extends || wanted,
            )?
        }
        "usage" => {
            let usage = usage(kernel, id)?;
            used(all, &usage.classes, &usage.properties)
        }
        "flow" => all,
        "map" => {
            let legend = legend
                .as_ref()
                .ok_or_else(|| Error::Internal("a map was drawn with no legend read".into()))?;
            options.rows = false;
            options.direction = "DOWN".into();
            options.order = (0..legend.bands.len())
                .map(|band| format!("band::{band}"))
                .collect();
            key = legend
                .bands
                .iter()
                .enumerate()
                .map(|(band, of)| (band, of.title.clone()))
                .collect();
            let map = legend.map(all);
            options.before = legend.rows(&map);
            map
        }
        "containment" => {
            // Every link's name is a way to nest, listed before nesting takes the nesting links
            // away.
            let names: BTreeSet<String> = all
                .links
                .iter()
                .filter_map(|link| link.label.clone())
                .collect();
            let by_name = |name: String| Choice {
                value: name.clone(),
                title: name,
            };
            choices.insert("nest", names.into_iter().map(by_name).collect());
            match ask.nest.as_deref().filter(|by| !by.is_empty()) {
                Some(by) => contained(all, by),
                None => all,
            }
        }
        "neighbourhood" => around(
            all,
            focus.ok_or_else(|| choose("element"))?,
            set.depth(),
            &|_| true,
        )?,
        "trace" => {
            let from = focus.ok_or_else(|| choose("element"))?;
            let start = named(&all, from)
                .map(|node| node.id.clone())
                .ok_or_else(|| Error::NotFound(format!("`{from}` is not in this model")))?;
            // Where a trace may end: what can be reached from where it starts.
            let reached = downstream(&all, &start, true);
            let mut ends: Vec<Choice> = all
                .things()
                .into_iter()
                .filter(|node| node.id != start && reached.contains(&node.id))
                .map(|node| Choice {
                    value: node.id.clone(),
                    title: node.label.clone(),
                })
                .collect();
            ends.sort_by(|a, b| a.title.cmp(&b.title));
            choices.insert("to", ends);
            traced(all, &start, ask.to.as_deref().filter(|to| !to.is_empty()))?
        }
        "overview" => {
            options.rows = false;
            options.algorithm = "rectpacking".into();
            Graph {
                links: Vec::new(),
                ..all
            }
        }
        other => {
            return Err(Error::Internal(format!(
                "the view {other} is in the catalogue and cannot be drawn yet"
            )));
        }
    };
    // Grouping, for the views that listen to it. A map's bands are its grouping.
    graph = match group.as_str() {
        "package" => by_package(graph, &package),
        "class" => by_class(graph),
        _ => graph,
    };
    // Colour: by the file that says a thing; else a map by its bands, which it has already; else by
    // package, or by class where a model is not grouped by package. A thing keeps its colour from
    // one view to the next.
    if colour == "file" {
        let (said, files) = said_in(project, kernel, &ask.target)?;
        let unknown = files.len();
        let seen = toned(&mut graph, &|node| {
            said.get(&node.id).copied().unwrap_or(unknown)
        });
        key = seen
            .into_iter()
            .map(|tone| {
                (
                    tone,
                    files
                        .get(tone)
                        .cloned()
                        .unwrap_or_else(|| "File not known".to_string()),
                )
            })
            .collect();
    } else if view.name != "map" {
        let by_package = of_schema || group == "package";
        let mut names: Vec<(bool, String)> = if by_package {
            package.values().map(|name| (false, name.clone())).collect()
        } else {
            Vec::new()
        };
        let class_of: HashMap<String, String> = if by_package {
            HashMap::new()
        } else {
            graph
                .things()
                .into_iter()
                .map(|node| (node.id.clone(), node.kind.clone().unwrap_or_default()))
                .collect()
        };
        // `by_class` took the class off its members; the container still says it.
        let mut held: HashMap<String, String> = HashMap::new();
        for container in graph
            .nodes
            .iter()
            .filter(|node| node.grouping && node.id.starts_with("class::"))
        {
            container.walk(&mut |inner| {
                held.insert(inner.id.clone(), container.label.clone());
            });
        }
        let class = |node: &Node| {
            held.get(&node.id)
                .or_else(|| class_of.get(&node.id))
                .cloned()
                .unwrap_or_default()
        };
        if !by_package {
            names = graph
                .things()
                .into_iter()
                .map(|node| (false, class(node)))
                .collect();
        }
        names.push((true, NO_PACKAGE.to_string()));
        names.sort();
        names.dedup();
        let tone = |node: &Node| {
            let name = if by_package {
                package.get(&node.id).cloned()
            } else {
                Some(class(node))
            };
            let wanted = name
                .map(|name| (false, name))
                .unwrap_or((true, NO_PACKAGE.to_string()));
            names
                .iter()
                .position(|known| *known == wanted)
                .unwrap_or(PLAIN)
        };
        let seen = toned(&mut graph, &tone);
        key = seen
            .into_iter()
            .filter_map(|tone| names.get(tone).map(|(_, name)| (tone, name.clone())))
            .collect();
    }
    let (mut containers, mut groups) = (Vec::new(), Vec::new());
    graph.walk(&mut |node| {
        if !node.children.is_empty() {
            containers.push(node.id.clone());
        }
        if node.grouping {
            groups.push(node.id.clone());
        }
    });
    let shown = if ask.shut.is_empty() {
        graph.clone()
    } else {
        collapsed(graph.clone(), &ask.shut)
    };
    let placed = bench_view::placed(&shown, &options)
        .map_err(|problem| Error::Internal(problem.to_string()))?;
    let svg = bench_view::draw::svg(&placed);
    Ok(Drawn {
        view,
        title: format!("{} of {id}", view.title),
        graph,
        placed,
        svg,
        key,
        choices,
        containers,
        groups,
    })
}

/// What `view` answers: a picture or, for the matrix, a grid. `kind` says which.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Shown {
    Picture(Picture),
    Grid(Grid),
}

/// A view as a picture, laid out and drawn, with what the page needs beside it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Picture {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    pub title: String,
    /// The picture. Each shape that stands for a thing carries the thing's id as `data-element`.
    pub svg: String,
    pub width: f64,
    pub height: f64,
    /// How many things are drawn.
    pub things: usize,
    /// How many links are drawn.
    pub links: usize,
    /// What the colours mean.
    pub key: Vec<Key>,
    /// The choices that depend on what is in the picture, by the name of the control they are of.
    pub choices: BTreeMap<&'static str, Vec<Choice>>,
    /// The ids of the containers that can be drawn shut, as `shut` takes them.
    pub containers: Vec<String>,
    /// The ids of the boxes that are only groupings, not things to select.
    pub groups: Vec<String>,
}

/// One colour of a picture, and what it stands for.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Key {
    /// What the colour stands for: a package, a class, a band, a file.
    pub name: String,
    /// The colour inside a box, as CSS writes it.
    pub fill: &'static str,
    /// The colour of a box's edge, as CSS writes it.
    pub line: &'static str,
}

/// A view as a grid of words.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Grid {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    pub title: String,
    /// What each row is of, from the top.
    pub rows: Vec<String>,
    /// What each column is of, from the left.
    pub columns: Vec<String>,
    /// A row of cells for each of `rows`, with a cell for each of `columns`.
    pub cells: Vec<Vec<String>>,
    /// What a cell says, as a sentence.
    pub what: &'static str,
}

/// Answers which of these link to which of those, as a grid. For a schema, class by class, each
/// cell the properties that refer; for a model, class by class, each cell how many links there
/// are, by name.
///
/// # Errors
///
/// As [`whole`]: the target is not one, is not there, or cannot be read.
pub fn matrix(kernel: &mut Kernel, target: &str) -> Result<Grid, Error> {
    let (of_schema, id) = library::target(target)?;
    let graph = whole(kernel, target, "name")?.graph;
    let of: HashMap<&str, String> = graph
        .nodes
        .iter()
        .map(|node| {
            (
                node.id.as_str(),
                if of_schema {
                    node.label.clone()
                } else {
                    node.kind.clone().unwrap_or_default()
                },
            )
        })
        .collect();
    let mut cells: BTreeMap<(String, String), BTreeMap<String, usize>> = BTreeMap::new();
    for link in graph
        .links
        .iter()
        .filter(|link| link.kind != LinkKind::Extends)
    {
        if let (Some(from), Some(to)) = (of.get(link.from.as_str()), of.get(link.to.as_str())) {
            *cells
                .entry((from.clone(), to.clone()))
                .or_default()
                .entry(link.label.clone().unwrap_or_default())
                .or_default() += 1;
        }
    }
    let rows: BTreeSet<&String> = cells.keys().map(|(from, _)| from).collect();
    let columns: BTreeSet<&String> = cells.keys().map(|(_, to)| to).collect();
    let said = |names: &BTreeMap<String, usize>| {
        names
            .iter()
            .map(|(name, count)| {
                if of_schema {
                    name.clone()
                } else {
                    format!("{name} {count}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let grid: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| {
                    cells
                        .get(&((*row).clone(), (*column).clone()))
                        .map(said)
                        .unwrap_or_default()
                })
                .collect()
        })
        .collect();
    let what = if of_schema {
        "the properties by which the class on the left refers to the class above"
    } else {
        "the links from elements of the class on the left to elements of the class above, by name, \
         with how many"
    };
    Ok(Grid {
        target: target.to_string(),
        view: "matrix",
        title: format!("Matrix of {id}"),
        rows: rows.into_iter().cloned().collect(),
        columns: columns.into_iter().cloned().collect(),
        cells: grid,
        what,
    })
}

/// Answers the `view` command: a picture with what the page needs beside it, or a grid.
///
/// # Errors
///
/// [`Error::Invalid`] when the arguments are not those of a view, and otherwise as [`draw`] and
/// [`matrix`].
pub fn view(project: &Project, kernel: &mut Kernel, arguments: &Value) -> Result<Shown, Error> {
    let given = match arguments {
        Value::Null => Value::Object(serde_json::Map::new()),
        given => given.clone(),
    };
    let ask: Ask = serde_json::from_value(given).map_err(|problem| {
        Error::Invalid(format!(
            "the arguments of view are not as they should be: {problem}"
        ))
    })?;
    let (of_schema, _) = library::target(&ask.target)?;
    let named = ask.view.as_deref().map(|name| find(of_schema, name));
    if named.transpose()?.is_some_and(|view| view.grid) {
        return matrix(kernel, &ask.target).map(Shown::Grid);
    }
    let drawn = draw(project, kernel, &ask)?;
    let (things, links) = counted(&drawn.placed.shapes);
    let key = drawn
        .key
        .into_iter()
        .map(|(tone, name)| {
            let (fill, line) = TONES[tone % TONES.len()];
            Key { name, fill, line }
        })
        .collect();
    Ok(Shown::Picture(Picture {
        target: ask.target,
        view: drawn.view.name,
        title: drawn.title,
        svg: drawn.svg,
        width: drawn.placed.width,
        height: drawn.placed.height,
        things,
        links,
        key,
        choices: drawn.choices,
        containers: drawn.containers,
        groups: drawn.groups,
    }))
}

/// Counts the things and the links among a picture's shapes. A container that is only a grouping
/// is not a thing.
fn counted(shapes: &[Shape]) -> (usize, usize) {
    let (mut things, mut links) = (0, 0);
    for shape in shapes {
        match shape {
            Shape::Box { .. } => things += 1,
            Shape::Link { .. } => links += 1,
            Shape::Container { grouping, .. } => things += usize::from(!grouping),
        }
    }
    (things, links)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thing(id: &str, kind: &str) -> Node {
        Node {
            id: id.into(),
            label: id.into(),
            kind: Some(kind.into()),
            ..Default::default()
        }
    }

    fn link(from: &str, name: &str, to: &str) -> Link {
        Link {
            kind: LinkKind::Reference,
            from: from.into(),
            to: to.into(),
            label: Some(name.into()),
            from_row: false,
            mark: None,
            back: false,
        }
    }

    /// programme has two projects; one project delivers a system; an owner stands apart.
    fn small() -> Graph {
        Graph {
            title: "small".into(),
            nodes: vec![
                thing("programme", "Programme"),
                thing("p1", "Project"),
                thing("p2", "Project"),
                thing("system", "System"),
                thing("owner", "Owner"),
            ],
            links: vec![
                link("programme", "hasProject", "p1"),
                link("programme", "hasProject", "p2"),
                link("p1", "delivers", "system"),
                link("programme", "ownedBy", "owner"),
            ],
        }
    }

    #[test]
    fn containment_nests_by_the_chosen_link_and_keeps_the_others() {
        let nested = contained(small(), "hasProject");
        let programme = nested
            .nodes
            .iter()
            .find(|node| node.id == "programme")
            .unwrap();
        assert_eq!(
            programme
                .children
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>(),
            ["p1", "p2"]
        );
        assert_eq!(
            nested.nodes.len(),
            3,
            "the projects are no longer at the top"
        );
        assert_eq!(
            nested.links.len(),
            2,
            "the nesting links are drawn as nesting, not as lines"
        );
        assert_eq!(nested.things().len(), 5, "nothing is lost");
    }

    #[test]
    fn containment_does_not_follow_a_loop() {
        let mut graph = small();
        graph.links.push(link("p1", "hasProject", "programme"));
        let nested = contained(graph, "hasProject");
        assert_eq!(nested.things().len(), 5);
        assert!(
            nested
                .links
                .iter()
                .any(|l| l.from == "p1" && l.to == "programme"),
            "the link that would close the loop stays a line"
        );
    }

    #[test]
    fn a_shut_container_takes_its_contents_links_once() {
        let mut graph = by_class(small());
        graph.links.push(link("p2", "delivers", "system"));
        let shut = collapsed(graph, &["class::Project".to_string()]);
        let projects = shut
            .nodes
            .iter()
            .find(|node| node.id == "class::Project")
            .unwrap();
        assert_eq!(projects.holds, Some(2));
        assert!(projects.children.is_empty());
        assert_eq!(
            shut.links
                .iter()
                .filter(|l| l.from == "class::Project" && l.to == "system")
                .count(),
            1,
            "two links into one"
        );
        assert_eq!(
            shut.links
                .iter()
                .filter(|l| l.from == "programme" && l.to == "class::Project")
                .count(),
            1
        );
    }

    #[test]
    fn around_keeps_what_is_within_reach_either_way() {
        let near = around(small(), "p1", 1, &|_| true).unwrap();
        let mut ids: Vec<&str> = near.nodes.iter().map(|n| n.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["p1", "programme", "system"]);
        assert_eq!(around(small(), "p1", 2, &|_| true).unwrap().nodes.len(), 5);
        assert!(around(small(), "nobody", 1, &|_| true).is_err());
    }

    #[test]
    fn a_trace_keeps_what_lies_between_two_things() {
        let mut graph = small();
        graph.links.push(link("p2", "delivers", "owner"));
        let path = traced(graph.clone(), "programme", Some("system")).unwrap();
        let mut ids: Vec<&str> = path.nodes.iter().map(|n| n.id.as_str()).collect();
        ids.sort();
        assert_eq!(
            ids,
            ["p1", "programme", "system"],
            "p2 and the owner are not on the way"
        );
        assert_eq!(path.links.len(), 2);
        assert_eq!(
            traced(graph.clone(), "p1", None).unwrap().nodes.len(),
            2,
            "with no end, everything downstream"
        );
        assert!(
            traced(graph, "system", Some("programme")).is_err(),
            "links are followed forwards only"
        );
    }

    #[test]
    fn usage_counts_and_fades_what_nothing_uses() {
        let mut class = thing("s#Risk", "x");
        class.kind = None;
        class.rows.push(Row {
            name: "impact".into(),
            value: "string".into(),
            to: None,
            many: false,
        });
        let graph = Graph {
            title: "s".into(),
            nodes: vec![
                class,
                Node {
                    id: "s#Hub".into(),
                    label: "Hub".into(),
                    ..Default::default()
                },
            ],
            links: vec![],
        };
        let shown = used(
            graph,
            &BTreeMap::from([("s#Risk".to_string(), 3)]),
            &BTreeMap::from([("impact".to_string(), 2)]),
        );
        assert_eq!(
            (
                shown.nodes[0].kind.as_deref(),
                shown.nodes[0].faded,
                shown.nodes[0].rows[0].value.as_str()
            ),
            (Some("3 elements"), false, "string  ×2")
        );
        assert_eq!(
            (shown.nodes[1].kind.as_deref(), shown.nodes[1].faded),
            (Some("0 elements"), true)
        );
    }

    #[test]
    fn by_package_puts_things_in_their_packages_and_the_rest_last() {
        let package = HashMap::from([
            ("p1".to_string(), "Delivery".to_string()),
            ("p2".to_string(), "Delivery".to_string()),
            ("system".to_string(), "Operations".to_string()),
        ]);
        // Whatever grouping there was is taken away first; a thing keeps what is nested in it.
        let grouped = by_package(by_class(contained(small(), "delivers")), &package);
        let said: Vec<(&str, Vec<&str>)> = grouped
            .nodes
            .iter()
            .map(|node| {
                (
                    node.label.as_str(),
                    node.children
                        .iter()
                        .map(|child| child.id.as_str())
                        .collect(),
                )
            })
            .collect();
        assert_eq!(
            said,
            [
                ("Delivery", vec!["p1", "p2"]),
                ("No package", vec!["owner", "programme"])
            ]
        );
        assert_eq!(
            grouped.things().len(),
            5,
            "the system is still there, inside the project that delivers it"
        );
        assert!(
            grouped
                .nodes
                .iter()
                .all(|node| node.grouping && node.id.starts_with("package::"))
        );
    }

    #[test]
    fn a_grouping_takes_the_tone_its_things_share() {
        let mut graph = by_class(small());
        let seen = toned(&mut graph, &|node| if node.id == "p2" { 3 } else { 1 });
        let tone = |id: &str| graph.nodes.iter().find(|node| node.id == id).unwrap().tone;
        assert_eq!(
            (tone("class::Programme"), tone("class::Project")),
            (1, PLAIN),
            "one colour inside, that colour; two, a plain one"
        );
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [1, 3]);
    }

    #[test]
    fn every_view_in_the_catalogue_has_controls_the_table_knows() {
        for view in VIEWS {
            assert!(
                view.schema || view.model,
                "{} is a view of nothing",
                view.name
            );
            for (name, start) in view.controls {
                let control = CONTROLS
                    .iter()
                    .find(|control| control.name == *name)
                    .unwrap_or_else(|| {
                        panic!("{} listens to {name}, which is not a control", view.name)
                    });
                match start {
                    Is(value) => assert!(
                        control.choices.iter().any(|(known, _)| known == value),
                        "{} starts {name} at {value}, which is not one of its choices",
                        view.name
                    ),
                    Start::Tick(_) => assert!(
                        control.choices.is_empty(),
                        "{} starts {name} on or off, and it is a choice",
                        view.name
                    ),
                }
            }
        }
    }
}
