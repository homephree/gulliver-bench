//! View data to an ELK graph, in elkjs's JSON. Sizes are decided here, before ELK sees anything.
//!
//! Text is measured by a rule of thumb: a fixed share of the font size for each character.

use super::data::{Graph, Link, LinkKind, Node};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

/// The height of the line a box's label is written on.
pub const TITLE_HEIGHT: f64 = 26.0;
/// The height of the small line above a label, where a box has one.
pub const KIND_HEIGHT: f64 = 12.0;
/// The height of one row of a box's compartment.
pub const ROW_HEIGHT: f64 = 16.0;
/// The space between a box's edge and its writing.
pub const PAD: f64 = 10.0;
/// The font size of a box's label.
pub const TITLE_SIZE: f64 = 13.0;
/// The font size of the small line above a label.
pub const KIND_SIZE: f64 = 10.0;
/// The font size of a row.
pub const ROW_SIZE: f64 = 11.0;
/// The font size of a link's name.
pub const LABEL_SIZE: f64 = 10.0;
/// The height of a container's title.
pub const GROUP_TITLE: f64 = 30.0;

/// How the boxes of a view are arranged: one of ELK's algorithms. Each is written, in a call and in
/// an answer, as ELK names it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Layout {
    /// In layers along the direction, each link running from one layer to a later one.
    #[default]
    #[serde(rename = "layered")]
    Layered,
    /// As a tree, each box under the one that leads to it.
    #[serde(rename = "mrtree")]
    Tree,
    /// Packed into a rectangle, taking no account of the links.
    #[serde(rename = "rectpacking")]
    Packed,
    /// Boxes that are linked a set distance apart.
    #[serde(rename = "stress")]
    Stress,
    /// Boxes pushed apart, and pulled together by their links.
    #[serde(rename = "force")]
    Force,
}

impl Layout {
    /// Every layout, in the order a person is offered them.
    pub const ALL: &'static [Layout] = &[
        Layout::Layered,
        Layout::Tree,
        Layout::Packed,
        Layout::Stress,
        Layout::Force,
    ];

    /// Returns the algorithm's id, as ELK's `elk.algorithm` option takes it.
    pub fn elk_algorithm(self) -> &'static str {
        match self {
            Layout::Layered => "org.eclipse.elk.layered",
            Layout::Tree => "org.eclipse.elk.mrtree",
            Layout::Packed => "org.eclipse.elk.rectpacking",
            Layout::Stress => "org.eclipse.elk.stress",
            Layout::Force => "org.eclipse.elk.force",
        }
    }
}

/// Which way a layout runs. Each is written, in a call and in an answer, as ELK names it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Direction {
    /// From left to right.
    #[default]
    #[serde(rename = "RIGHT")]
    Right,
    /// From top to bottom.
    #[serde(rename = "DOWN")]
    Down,
}

impl Direction {
    /// Every direction, in the order a person is offered them.
    pub const ALL: &'static [Direction] = &[Direction::Right, Direction::Down];

    /// Returns the direction, as ELK's `elk.direction` option takes it.
    pub fn elk_direction(self) -> &'static str {
        match self {
            Direction::Right => "RIGHT",
            Direction::Down => "DOWN",
        }
    }
}

/// How a view is placed and drawn: what is shown of it, and how it is arranged.
#[derive(Debug, Clone)]
pub struct Options {
    /// Draw each box's compartment of rows.
    pub rows: bool,
    /// Draw the links that say one class is a kind of another.
    pub extends: bool,
    /// Draw the links that are references and relationships.
    pub references: bool,
    /// Write a link's name on it, where it does not leave from a row.
    pub labels: bool,
    /// How the boxes are arranged.
    pub layout: Layout,
    /// Which way the arrangement runs.
    pub direction: Direction,
    /// Ids of boxes or containers to keep in this order along the direction, whatever the links
    /// between them say: a map's bands. The placer is given an unseen link from each to the next.
    pub order: Vec<String>,
    /// Pairs of ids, the first to be placed before the second along the direction: how a view wraps
    /// a long row of boxes into several. The placer is given an unseen link for each.
    pub before: Vec<(String, String)>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            rows: true,
            extends: false,
            references: true,
            labels: true,
            layout: Layout::default(),
            direction: Direction::default(),
            order: Vec::new(),
            before: Vec::new(),
        }
    }
}

/// The width of `text` at `size`, near enough for a sans-serif face.
pub fn width(text: &str, size: f64) -> f64 {
    text.chars().count() as f64 * size * 0.56
}

/// Writes a row as its box shows it: the name, the value, and ` *` where there may be several.
pub fn row_text(row: &super::data::Row) -> String {
    format!(
        "{}: {}{}",
        row.name,
        row.value,
        if row.many { " *" } else { "" }
    )
}

/// Where a box's rows begin, below its kind line and its label.
pub fn head(node: &Node) -> f64 {
    TITLE_HEIGHT
        + if node.kind.is_some() {
            KIND_HEIGHT
        } else {
            0.0
        }
}

/// Returns the width and height of a box: wide enough for its longest line, and high enough for
/// its rows where they are drawn.
pub fn size(node: &Node, options: &Options) -> (f64, f64) {
    let mut wide = width(&node.label, TITLE_SIZE);
    if let Some(kind) = &node.kind {
        wide = wide.max(width(kind, KIND_SIZE) + 12.0);
    }
    if let Some(holds) = node.holds {
        wide = wide.max(width(&format!("{holds} inside"), ROW_SIZE));
    }
    let mut high = head(node);
    if node.holds.is_some() {
        high += ROW_HEIGHT + 4.0;
    } else if options.rows && !node.rows.is_empty() {
        for row in &node.rows {
            wide = wide.max(width(&row_text(row), ROW_SIZE));
        }
        high += node.rows.len() as f64 * ROW_HEIGHT + 6.0;
    }
    ((wide + 2.0 * PAD).ceil().max(80.0), high)
}

/// Returns the id of the port a link leaves a row from: the box's id and the row's name.
pub fn port_id(node: &str, row: &str) -> String {
    format!("{node}::{row}")
}

/// Whether a link is handed to ELK the other way round: `extends` under the tree layout, which
/// grows from a root, and any link the view marked `back`.
pub fn upside_down(options: &Options, link: &Link) -> bool {
    link.back != (link.kind == LinkKind::Extends && options.layout == Layout::Tree)
}

fn ported(options: &Options) -> bool {
    options.rows && options.layout == Layout::Layered
}

/// The links that are drawn, in the order both `graph` and `place::scene` number them.
pub fn drawn<'a>(graph: &'a Graph, options: &Options) -> Vec<&'a Link> {
    let mut known = HashSet::new();
    graph.walk(&mut |node| {
        known.insert(node.id.as_str());
    });
    graph
        .links
        .iter()
        .filter(|link| match link.kind {
            LinkKind::Extends => options.extends,
            LinkKind::Reference | LinkKind::Relationship => options.references,
        })
        .filter(|link| known.contains(link.from.as_str()) && known.contains(link.to.as_str()))
        .collect()
}

fn node(node: &Node, options: &Options, leaving: &Leaving) -> Value {
    if !node.children.is_empty() {
        let top = GROUP_TITLE
            + if node.kind.is_some() {
                KIND_HEIGHT
            } else {
                0.0
            }
            + 6.0;
        let children: Vec<Value> = node
            .children
            .iter()
            .map(|child| self::node(child, options, leaving))
            .collect();
        let smallest = format!("({},{})", width(&node.label, TITLE_SIZE) + 28.0, top + 14.0);
        return json!({
            "id": node.id,
            "children": children,
            "layoutOptions": {
                "elk.padding": format!("[top={top},left=14,bottom=14,right=14]"),
                "elk.nodeSize.constraints": "MINIMUM_SIZE",
                "elk.nodeSize.minimum": smallest,
            },
        });
    }
    let (wide, high) = size(node, options);
    let mut ports = Vec::new();
    if ported(options) && node.holds.is_none() {
        for (index, row) in node.rows.iter().enumerate() {
            if leaving.contains(&(node.id.as_str(), row.name.as_str())) {
                let y = head(node) + index as f64 * ROW_HEIGHT + ROW_HEIGHT / 2.0;
                ports.push(json!({
                    "id": port_id(&node.id, &row.name),
                    "x": wide,
                    "y": y,
                    "width": 0.0,
                    "height": 0.0,
                    "layoutOptions": { "elk.port.side": "EAST" },
                }));
            }
        }
    }
    let fixed = !ports.is_empty();
    let mut out = json!({ "id": node.id, "width": wide, "height": high, "ports": ports });
    if fixed {
        out["layoutOptions"] = json!({ "elk.portConstraints": "FIXED_POS" });
    }
    out
}

/// Whether this link leaves from a row's port, and so wants no label.
pub fn from_port(link: &Link, options: &Options) -> bool {
    link.from_row && link.label.is_some() && ported(options)
}

/// The ports links leave by: each plain box with each name a link leaves it under. A link from a
/// port is drawn from the row of its box that names it.
type Leaving<'a> = HashSet<(&'a str, &'a str)>;

/// Finds the ports the links leave by, where links are drawn from ports.
fn leaving<'a>(graph: &'a Graph, links: &[&'a Link], options: &Options) -> Leaving<'a> {
    let mut plain = HashSet::new();
    graph.walk(&mut |node| {
        if node.children.is_empty() && node.holds.is_none() {
            plain.insert(node.id.as_str());
        }
    });
    links
        .iter()
        .filter(|link| from_port(link, options) && plain.contains(link.from.as_str()))
        .filter_map(|link| Some((link.from.as_str(), link.label.as_deref()?)))
        .collect()
}

/// Writes the edges that only keep an order: each box the options order before the next, and each
/// pair they say is one before the other, where both are in the picture.
fn ordering(graph: &Graph, options: &Options) -> Vec<Value> {
    let mut known = HashSet::new();
    graph.walk(&mut |node| {
        known.insert(node.id.as_str());
    });
    let kept: Vec<&String> = options
        .order
        .iter()
        .filter(|id| known.contains(id.as_str()))
        .collect();
    let said = options.before.iter();
    let said = said.filter(|(a, b)| known.contains(a.as_str()) && known.contains(b.as_str()));
    let pairs = kept
        .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .chain(said.map(|(a, b)| (a, b)));
    pairs
        .enumerate()
        .map(|(index, (a, b))| {
            json!({ "id": format!("order{index}"), "sources": [a], "targets": [b] })
        })
        .collect()
}

/// Writes one link as an edge: from its port where it leaves by one, turned about where the
/// layout reads it upside down, and with its name where names are shown and no port says it.
fn edge(index: usize, link: &Link, leaving: &Leaving, options: &Options) -> Value {
    let port = link
        .label
        .as_deref()
        .filter(|label| leaving.contains(&(link.from.as_str(), *label)));
    let source = port
        .map(|label| port_id(&link.from, label))
        .unwrap_or_else(|| link.from.clone());
    let mut edge = if upside_down(options, link) {
        json!({ "id": format!("e{index}"), "sources": [link.to], "targets": [source] })
    } else {
        json!({ "id": format!("e{index}"), "sources": [source], "targets": [link.to] })
    };
    if let (Some(label), None, true) = (&link.label, port, options.labels) {
        edge["labels"] = json!([{
            "id": format!("l{index}"),
            "text": label,
            "width": width(label, LABEL_SIZE) + 6.0,
            "height": 13.0,
        }]);
    }
    edge
}

/// The ELK graph: containers, boxes, a port for each row a link leaves from, and the links as edges
/// held at the root.
pub fn graph(graph: &Graph, options: &Options) -> Value {
    let links = drawn(graph, options);
    let leaving = leaving(graph, &links, options);
    let edges: Vec<Value> = links
        .iter()
        .enumerate()
        .map(|(index, link)| edge(index, link, &leaving, options))
        .chain(ordering(graph, options))
        .collect();
    let children: Vec<Value> = graph
        .nodes
        .iter()
        .map(|child| node(child, options, &leaving))
        .collect();
    json!({
        "id": "root",
        "layoutOptions": {
            "elk.algorithm": options.layout.elk_algorithm(),
            "elk.direction": options.direction.elk_direction(),
            "elk.hierarchyHandling": "INCLUDE_CHILDREN",
            "elk.edgeRouting": "ORTHOGONAL",
            "elk.spacing.nodeNode": "22",
            "elk.spacing.edgeNode": "14",
            "elk.spacing.edgeEdge": "8",
            "elk.spacing.edgeLabel": "3",
            "elk.layered.spacing.nodeNodeBetweenLayers": "56",
            "elk.layered.spacing.edgeNodeBetweenLayers": "16",
            "elk.layered.considerModelOrder.strategy": "NODES_AND_EDGES",
            "elk.stress.desiredEdgeLength": "190",
            "elk.padding": "[top=20,left=20,bottom=20,right=20]",
        },
        "children": children,
        "edges": edges,
    })
}
