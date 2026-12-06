//! View data: boxes, some inside others, and the links between them, as plain objects. A box is a class in a schema
//! view and an element in a model view; a box that holds others is drawn as a container. Every box carries the id of
//! the thing it stands for, so a drawn shape can be clicked.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Graph {
    pub title: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Node {
    /// The IRI of what this stands for, or a made-up id for a container that is only a grouping.
    pub id: String,
    pub label: String,
    /// The small line above the label: an element's class.
    pub kind: Option<String>,
    pub rows: Vec<Row>,
    /// Which colour of the theme: the caller gives the same number to things that belong together.
    pub tone: usize,
    pub children: Vec<Node>,
    /// Only a grouping (a package, a class of elements), not a thing in the model.
    pub grouping: bool,
    /// How many boxes a collapsed container stands for.
    pub holds: Option<usize>,
    /// In a comparison: what became of it.
    pub mark: Option<Mark>,
    /// Drawn pale: there, but not the point (an unused class in a usage view).
    #[serde(default)]
    pub faded: bool,
}

/// What became of a thing or a link between two variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Added,
    Removed,
    Changed,
}

/// One line of a box's compartment: a property and its range (schema) or its value (model). `to` is the id of the
/// box it refers to, when it refers to one.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Row {
    pub name: String,
    pub value: String,
    pub to: Option<String>,
    pub many: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkKind {
    Extends,
    Reference,
    Relationship,
}

/// A link between two boxes. `label` is the property or relationship type; with `from_row` the link leaves from the
/// row of that name and needs no label of its own.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub kind: LinkKind,
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub from_row: bool,
    #[serde(default)]
    pub mark: Option<Mark>,
    /// Placed as if it ran the other way, and drawn as it is. A view sets this on the links that run against the
    /// order it wants its containers in (a map's bands, top to bottom), so the placer keeps that order.
    #[serde(default)]
    pub back: bool,
}

impl Node {
    pub fn walk<'a>(&'a self, visit: &mut dyn FnMut(&'a Node)) {
        visit(self);
        for child in &self.children {
            child.walk(visit);
        }
    }
}

impl Graph {
    pub fn walk<'a>(&'a self, visit: &mut dyn FnMut(&'a Node)) {
        for node in &self.nodes {
            node.walk(visit);
        }
    }

    /// The boxes that are things (not groupings), however deep.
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
