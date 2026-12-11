//! The text: every thing of a target with what it says and what it links to, as words and not a
//! picture. It is where a target opens. (The story of a model told in the order of its bands,
//! DESIGN.md §6.1, is a later step and will be another view.)

use super::Versions;
use super::whole::Whole;
use super::{Show, View};
use crate::library::{Kind, NO_PACKAGE, Target};
use bench_view::{Change, Graph, Link, LinkKind, Node};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use ts_rs::TS;

/// The text's row of the catalogue.
pub static VIEW: View = View {
    name: "text",
    title: "Text",
    of: &[Kind::Schema, Kind::Model],
    about: "Every thing with what it says and what it links to, as words, package by package.",
    focus: false,
    controls: &[],
    show: Show::Text(text),
};

/// The changes' row of the catalogue: the text, of only what differs.
pub static CHANGES: View = View {
    name: "changes",
    title: "Changes",
    of: &[Kind::Schema, Kind::Model],
    about: "Only what differs from common, or from the version it is compared with: every thing \
            added, changed and removed, as words, with what each said before.",
    focus: false,
    controls: &[],
    show: Show::Changes(changes),
};

/// A view as words.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Text {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    /// What the text is of, for a person to read.
    pub title: String,
    /// The packages in name order, then what has no package.
    pub packages: Vec<TextPackage>,
    /// Which version this is of, and what it is set beside. Things, and where the difference is
    /// shown in full their lines, say what became of them.
    pub versions: Versions,
}

/// The things of one package, as words.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextPackage {
    /// The package's name. For the things that have none, `No package`.
    pub name: String,
    /// Its things, in name order.
    pub things: Vec<TextThing>,
}

/// One class or element, as words.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextThing {
    /// Its id in full: what selecting it gives to `thing`.
    pub id: String,
    /// Its name.
    pub name: String,
    /// An element's class. A class has none.
    pub class: Option<String>,
    /// What it says: an element's properties with their values, a class's with what each holds.
    pub says: Vec<TextLine>,
    /// The links that leave it, apart from those a line of `says` already stands for.
    pub links: Vec<TextLink>,
    /// In a comparison: what became of it. A thing that is the same in both has none.
    pub change: Option<Change>,
    /// In a comparison: the name it had in the other version, when that was another name.
    pub was_name: Option<String>,
}

/// One property of a thing.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextLine {
    /// The property's name.
    pub name: String,
    /// An element's value of it, or what a class's property holds.
    pub value: String,
    /// The id of the class a class's property refers to, when it refers to one.
    pub to: Option<String>,
    /// In a comparison: `added` for a line only this version says, `removed` for one only the
    /// other says, which is listed here so that it can be seen.
    pub change: Option<Change>,
}

/// One link that leaves a thing.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextLink {
    /// The link's name. `extends` where one class is a kind of another.
    pub name: String,
    /// The id of the thing it reaches.
    pub to: String,
    /// The name of the thing it reaches.
    pub to_name: String,
    /// In a comparison: `added` or `removed`, as a line's.
    pub change: Option<Change>,
}

/// Answers a target as words: its things by package, each with what it says and its links.
fn text(whole: &Whole, target: &Target) -> Text {
    worded(whole, target, &VIEW)
}

/// Answers a target as the words the changes view starts from: every thing, as the text has
/// it. The comparison then marks them, and only what differs is kept.
fn changes(whole: &Whole, target: &Target) -> Text {
    worded(whole, target, &CHANGES)
}

/// Puts everything in a target into words, as the view named.
fn worded(whole: &Whole, target: &Target, view: &View) -> Text {
    let names = Names::of(&whole.graph, &whole.name);
    let mut packages: BTreeMap<(bool, &str), Vec<TextThing>> = BTreeMap::new();
    for node in &whole.graph.nodes {
        let package = whole.package.get(&node.id).map(String::as_str);
        let key = (package.is_none(), package.unwrap_or(NO_PACKAGE));
        let thing = names.thing(node, &whole.graph.links);
        packages.entry(key).or_default().push(thing);
    }
    let packages = packages.into_iter().map(|((_, name), mut things)| {
        things.sort_by(|a, b| a.name.cmp(&b.name));
        TextPackage {
            name: name.to_string(),
            things,
        }
    });
    Text {
        target: target.to_string(),
        view: view.name,
        title: format!("{} of {}", view.title, target.id),
        packages: packages.collect(),
        versions: Versions::default(),
    }
}

/// The name of every thing of a target, by its id.
pub struct Names<'a>(HashMap<&'a str, &'a str>);

impl<'a> Names<'a> {
    /// Reads the names: what each box is labelled, or its name in full where one was kept.
    pub fn of(graph: &'a Graph, full: &'a HashMap<String, String>) -> Names<'a> {
        let name = |node: &'a Node| {
            let label = full.get(&node.id).unwrap_or(&node.label);
            (node.id.as_str(), label.as_str())
        };
        Names(graph.nodes.iter().map(name).collect())
    }

    /// Returns a thing's name, or the last part of its id when it is not of this target.
    pub fn name(&self, id: &'a str) -> &'a str {
        self.0
            .get(id)
            .copied()
            .unwrap_or_else(|| crate::kernel::short(id))
    }

    /// Describes one thing in words.
    fn thing(&self, node: &'a Node, links: &'a [Link]) -> TextThing {
        let says = node.rows.iter().map(|row| TextLine {
            name: row.name.clone(),
            value: row.value.clone(),
            to: row.to.clone(),
            change: None,
        });
        let leaving = links
            .iter()
            .filter(|link| link.from == node.id && !link.from_row);
        let links = leaving.map(|link| TextLink {
            name: link_name(link),
            to: link.to.clone(),
            to_name: self.name(&link.to).to_string(),
            change: None,
        });
        TextThing {
            id: node.id.clone(),
            name: self.name(&node.id).to_string(),
            class: node.kind.clone(),
            says: says.collect(),
            links: links.collect(),
            change: None,
            was_name: None,
        }
    }
}

/// Returns what a link is called: its own name, or `extends` between two classes.
pub fn link_name(link: &Link) -> String {
    match (&link.label, link.kind) {
        (Some(label), _) => label.clone(),
        (None, LinkKind::Extends) => "extends".to_string(),
        (None, _) => "links to".to_string(),
    }
}
