//! View data: boxes, some inside others, and the links between them, as plain objects. A box is a
//! class in a schema view and an element in a model view; a box that holds others is drawn as a
//! container. Every box carries the id of the thing it stands for, so a drawn shape can be clicked.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A view: a titled set of boxes and the links between them.
///
/// This is all a picture is made from. It is plain data, so a view can be built, tested and sent
/// anywhere before it is placed or drawn.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Graph {
    /// The view's title, carried through to the placed scene.
    pub title: String,
    /// The outermost boxes. Each holds the boxes inside it.
    pub nodes: Vec<Node>,
    /// Every link, however deep its two ends are. A link with an end that is no box of the view is
    /// not drawn.
    pub links: Vec<Link>,
}

/// A box: a class in a schema view, an element in a model view, or a grouping of other boxes.
///
/// A box with [`children`](Node::children) is drawn as a container around them. `Node::default()`
/// gives an empty box to build on.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Node {
    /// The IRI of what this stands for, or a made-up id for a container that is only a grouping.
    pub id: String,
    /// The name written on the box.
    pub label: String,
    /// The small line above the label: an element's class.
    pub kind: Option<String>,
    /// The lines of the box's compartment, drawn when
    /// [`Options::rows`](crate::compose::Options::rows) is set.
    pub rows: Vec<Row>,
    /// Which colour of the theme: the caller gives the same number to things that belong together.
    pub tone: usize,
    /// The boxes inside this one. A box that has any is a container.
    pub children: Vec<Node>,
    /// Only a grouping (a package, a class of elements), not a thing in the model.
    pub grouping: bool,
    /// How many boxes a collapsed container stands for.
    pub holds: Option<usize>,
    /// What became of it between two versions, and how much of that is drawn.
    pub mark: Option<Mark>,
    /// Drawn pale: there, but not the point (an unused class in a usage view).
    #[serde(default)]
    pub faded: bool,
}

/// How what became of a thing is drawn on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    /// In full, as a comparison draws it: washed and outlined in the colour of what became of it.
    Full(Change),
    /// As a sign and no more: a heavier edge in that colour, on a thing that is otherwise drawn
    /// as it always is.
    Sign(Change),
}

impl Mark {
    /// Returns what became of the thing.
    pub fn change(self) -> Change {
        match self {
            Mark::Full(change) | Mark::Sign(change) => change,
        }
    }
}

/// What became of a thing or a link from one version to another. It is the one word for it,
/// in what is drawn and in what a command answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Change {
    /// Only the version compared to has it.
    Added,
    /// Only the version compared from has it.
    Removed,
    /// Both have it, and it does not say the same in each.
    Changed,
}

/// One line of a box's compartment: a property and its range (schema) or its value (model).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Row {
    /// The property's name.
    pub name: String,
    /// The property's range in a schema view, or its value in a model view.
    pub value: String,
    /// The id of the box the row refers to, when it refers to one.
    pub to: Option<String>,
    /// Whether the property may hold more than one value. Written as ` *` after the value.
    pub many: bool,
}

/// What a link says. It decides how the link is drawn, and which of
/// [`Options`](crate::compose::Options) shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkKind {
    /// One class is a kind of another. Drawn dashed with a hollow arrowhead, when
    /// [`Options::extends`](crate::compose::Options::extends) is set.
    Extends,
    /// A property of one box refers to another. Drawn when
    /// [`Options::references`](crate::compose::Options::references) is set.
    Reference,
    /// A relationship between two elements of a model. Drawn when
    /// [`Options::references`](crate::compose::Options::references) is set.
    Relationship,
}

/// A link between two boxes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    /// What the link says.
    pub kind: LinkKind,
    /// The id of the box it leaves.
    pub from: String,
    /// The id of the box it reaches.
    pub to: String,
    /// The property or relationship type.
    pub label: Option<String>,
    /// Whether the link leaves from the row named `label` of its box, and so needs no label of its
    /// own.
    pub from_row: bool,
    /// In a comparison: what became of it.
    #[serde(default)]
    pub mark: Option<Change>,
    /// Placed as if it ran the other way, and drawn as it is. A view sets this on the links that
    /// run against the order it wants its containers in (a map's bands, top to bottom), so the
    /// placer keeps that order.
    #[serde(default)]
    pub back: bool,
}

impl Node {
    /// Calls `visit` with this box and then with every box inside it, each box before the boxes it
    /// holds.
    pub fn walk<'a>(&'a self, visit: &mut dyn FnMut(&'a Node)) {
        visit(self);
        for child in &self.children {
            child.walk(visit);
        }
    }
}

impl Graph {
    /// Calls `visit` with every box of the view, however deep, each box before the boxes it holds.
    pub fn walk<'a>(&'a self, visit: &mut dyn FnMut(&'a Node)) {
        for node in &self.nodes {
            node.walk(visit);
        }
    }

    /// Returns the boxes that are things (not groupings), however deep.
    ///
    /// # Examples
    ///
    /// ```
    /// use bench_view::{Graph, Node};
    ///
    /// let need = Node { id: "need-1".into(), label: "A need".into(), ..Node::default() };
    /// let package = Node {
    ///     id: "package:interest".into(),
    ///     grouping: true,
    ///     children: vec![need],
    ///     ..Node::default()
    /// };
    /// let graph = Graph { nodes: vec![package], ..Graph::default() };
    ///
    /// let ids: Vec<&str> = graph.things().iter().map(|node| node.id.as_str()).collect();
    /// assert_eq!(ids, ["need-1"]);
    /// ```
    pub fn things(&self) -> Vec<&Node> {
        let mut out = Vec::new();
        self.walk(&mut |node| {
            if !node.grouping {
                out.push(node);
            }
        });
        out
    }
}
