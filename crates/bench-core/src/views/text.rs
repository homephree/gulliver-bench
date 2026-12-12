//! The text (DESIGN.md §6.1): every thing of a target with what it says and what it links to, as
//! words and not a picture. It is where a target opens.
//!
//! It is written by rule, so the same model always gives the same words. A model whose project
//! has a legend is told as a story in the order of the map's bands, from the first band to the
//! last, and then whatever the map leaves off. A model with no legend, and any schema, is told
//! package by package. Each link a thing has is a plain sentence: the legend's words for it, or
//! the link's own name set out as words.

use super::whole::Whole;
use super::{Selected, Show, Versions, View};
use crate::legend::Legend;
use crate::library::{Kind, NO_PACKAGE, Target};
use bench_view::{Change, Graph, Link, LinkKind, Node};
use heck::ToSnakeCase;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use ts_rs::TS;

/// What the section is called that holds the things a legend places in no band.
pub const NOT_ON_THE_MAP: &str = "Not on the map";

/// The text's row of the catalogue.
pub static VIEW: View = View {
    name: "text",
    title: "Text",
    of: &[Kind::Schema, Kind::Model],
    about: "Every thing with what it says and what it links to, as words. A model with a legend \
            is told in the order of its map's bands; anything else, package by package.",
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
    /// What its sections are.
    pub by: ToldBy,
    /// The sections in reading order: the bands from the first to the last and then what is on
    /// none, or the packages in name order and then what has none.
    pub sections: Vec<TextSection>,
    /// Which version this is of, and what it is set beside. Things, and where the difference is
    /// shown in full their lines, say what became of them.
    pub versions: Versions,
    /// How much the selection kept, when the view was given one.
    pub selected: Option<Selected>,
}

/// What the sections of a text are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum ToldBy {
    /// The bands of the project's legend: the text reads the way the map does.
    Bands,
    /// The packages of the schema, or of the schema the model is of.
    Packages,
}

/// The things of one band or package, as words.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextSection {
    /// The band's title, or the package's name. For the things that are in none, `Not on the
    /// map` or `No package`.
    pub title: String,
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
    /// The link as words that make a sentence with the name of the thing it reaches: `is realised
    /// by`. They are the legend's words for the link, or its name set out as words.
    pub words: String,
    /// The id of the thing it reaches.
    pub to: String,
    /// The name of the thing it reaches.
    pub to_name: String,
    /// In a comparison: `added` or `removed`, as a line's.
    pub change: Option<Change>,
}

/// Answers a target as words: its things by band or by package, each with what it says and its
/// links.
fn text(whole: &Whole, target: &Target, legend: Option<&Legend>) -> Text {
    worded(whole, target, &VIEW, legend)
}

/// Answers a target as the words the changes view starts from: every thing, as the text has
/// it. The comparison then marks them, and only what differs is kept.
fn changes(whole: &Whole, target: &Target, legend: Option<&Legend>) -> Text {
    worded(whole, target, &CHANGES, legend)
}

/// Where a thing is told: the section it is in, and where that section comes in the text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    /// Where the section comes: the bands in the legend's order, the packages by name, and last
    /// what is in none.
    order: (usize, String),
    /// The section's title.
    title: String,
}

/// Which sections a text has, and which each thing is told in.
struct Told<'a> {
    whole: &'a Whole,
    /// The legend whose bands are the sections, when the text is told by bands.
    legend: Option<&'a Legend>,
}

impl<'a> Told<'a> {
    /// Chooses the sections of a text: the legend's bands when it places any thing of the
    /// target, and the packages otherwise.
    fn of(whole: &'a Whole, legend: Option<&'a Legend>) -> Told<'a> {
        let placed = |legend: &&Legend| {
            let classes = whole
                .graph
                .nodes
                .iter()
                .filter_map(|node| node.kind.as_deref());
            classes
                .into_iter()
                .any(|class| legend.band(class).is_some())
        };
        Told {
            whole,
            legend: legend.filter(placed),
        }
    }

    /// Returns what the sections are.
    fn by(&self) -> ToldBy {
        match self.legend {
            Some(_) => ToldBy::Bands,
            None => ToldBy::Packages,
        }
    }

    /// Returns where a thing is told.
    fn place(&self, node: &Node) -> Place {
        let in_none = |title: &str| Place {
            order: (usize::MAX, String::new()),
            title: title.to_string(),
        };
        let Some(legend) = self.legend else {
            let package = self.whole.package.get(&node.id);
            return package.map_or(in_none(NO_PACKAGE), |package| Place {
                order: (0, package.clone()),
                title: package.clone(),
            });
        };
        let band = node.kind.as_deref().and_then(|class| legend.band(class));
        band.map_or(in_none(NOT_ON_THE_MAP), |band| Place {
            order: (band, String::new()),
            title: legend.bands[band].title.clone(),
        })
    }
}

/// Puts everything in a target into words, as the view named.
fn worded(whole: &Whole, target: &Target, view: &View, legend: Option<&Legend>) -> Text {
    let told = Told::of(whole, legend);
    let names = Names::of(&whole.graph, &whole.name);
    let mut sections: BTreeMap<Place, Vec<TextThing>> = BTreeMap::new();
    for node in &whole.graph.nodes {
        let thing = names.thing(node, &whole.graph.links, told.legend);
        sections.entry(told.place(node)).or_default().push(thing);
    }
    let sections = sections.into_iter().map(|(place, mut things)| {
        things.sort_by(|a, b| a.name.cmp(&b.name));
        TextSection {
            title: place.title,
            things,
        }
    });
    Text {
        target: target.to_string(),
        view: view.name,
        title: format!("{} of {}", view.title, target.id),
        by: told.by(),
        sections: sections.collect(),
        versions: Versions::default(),
        selected: None,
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
    fn thing(&self, node: &'a Node, links: &'a [Link], legend: Option<&Legend>) -> TextThing {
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
            words: link_words(link, legend),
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

/// Returns a link as words that make a sentence with the name of what it reaches: the legend's
/// words for it, or its name set out as words. A name that ends in `By` is something done to the
/// thing, and is said so: `realisedBy` is `is realised by`.
fn link_words(link: &Link, legend: Option<&Legend>) -> String {
    let Some(name) = &link.label else {
        return match link.kind {
            LinkKind::Extends => "is a kind of".to_string(),
            _ => "links to".to_string(),
        };
    };
    if let Some(words) = legend.and_then(|legend| legend.words_for(name)) {
        return words.to_string();
    }
    let words = name.to_snake_case().replace('_', " ");
    match words.rsplit(' ').next() {
        Some("by") if !words.starts_with("is ") => format!("is {words}"),
        _ => words,
    }
}
