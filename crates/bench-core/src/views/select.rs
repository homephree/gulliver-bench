//! A selection (docs/QUERY-VIEWS.md §3): which things of a schema or a model a view keeps. It is
//! applied once, before any view, so every view of the catalogue shows a selection as it shows
//! everything.
//!
//! ```text
//! everything ──▶ Select ──▶ Chosen ──▶ the view (flow, map, table, text…)
//!                one of three        the things kept, and their setting
//! ```
//!
//! A selection is said one of three ways ([`Select`]): by a form, which the bench reads from
//! what it already holds; by a SPARQL SELECT, which Gulliver runs; or by one of Gulliver's
//! viewpoints. Whichever it is, it comes to the same thing: the ids of the things kept
//! ([`Chosen`]). Links are kept between the things kept.

use super::controls::Reach;
use super::whole::{Whole, in_full, named};
use crate::Error;
use crate::kernel::{Answered, Kernel, short};
use crate::library::{Kind, Target};
use crate::offers::{self, OfferedClass};
use bench_view::{Graph, Link, Node};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};
use ts_rs::TS;

/// Every class with the class it is a kind of.
const KINDS: &str = "SELECT ?class ?of WHERE { ?class rdfs:subClassOf ?of }";
/// The variable of a query whose things are kept. Without it, the query's first.
const THING: &str = "e";
/// The most rows of a query's answer that are kept to be listed.
const ROWS: usize = 500;

/// What `view` takes as `select`: which things are kept, said one of three ways.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Select {
    /// By what the things are and say: `{"form": {"classes": ["Service"]}}`.
    Form(Form),
    /// By a SPARQL SELECT, as `query` takes one: `{"query": "SELECT ?e WHERE { … }"}`. The
    /// things bound to `?e` are kept, or to the first variable when there is no `?e`.
    Query(String),
    /// By one of Gulliver's viewpoints on the library, by its id: `{"viewpoint": "…"}`.
    /// `selectable` lists those that apply.
    Viewpoint(String),
}

/// A selection by what things are and say. A thing is kept when everything said here holds of
/// it; a form that says nothing keeps everything.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Form {
    /// Classes, by name: a model's elements of any of them, or a schema's classes that are any
    /// of them. A class stands for itself and every kind of it.
    pub classes: Vec<String>,
    /// Packages, by name: the things in any of them. An element is in its class's package.
    pub packages: Vec<String>,
    /// Text that the thing's name, or something it says, holds. Capitals make no difference.
    pub says: Option<String>,
    /// Links the thing has, each by name.
    pub has: Vec<Linked>,
    /// Links the thing does not have, each by name.
    pub lacks: Vec<Linked>,
    /// A thing to stay near: its id in full, the last part of its id, or its name. Only it and
    /// what is within `steps` links of it are kept.
    pub near: Option<String>,
    /// With `near`: how many links away. 1 if not said.
    pub steps: Option<Reach>,
}

/// A link a thing has, or does not have.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Linked {
    /// The link's name.
    pub link: String,
    /// Which end of the link the thing is at. Either, if not said.
    #[serde(default)]
    pub end: End,
}

/// Which end of a link a thing is at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum End {
    /// Either end.
    #[default]
    Either,
    /// The link leaves the thing.
    Leaves,
    /// The link arrives at the thing.
    Arrives,
}

/// A link, as it is known among the links of one target: where it leaves, where it arrives, and
/// its name.
type LinkName = (String, String, Option<String>);

fn link_name(link: &Link) -> LinkName {
    (link.from.clone(), link.to.clone(), link.label.clone())
}

/// Returns a name as the bench holds it, from however a person wrote it: `Service`,
/// `phase:Service`, or its id in full.
fn bare(name: &str) -> &str {
    let name = short(name);
    name.rsplit_once(':').map_or(name, |(_, name)| name)
}

/// Returns the class a thing is of, as a selection by class reads it: an element's class, and
/// for a class, itself.
fn class_of(kind: Kind, node: &Node) -> &str {
    match kind {
        Kind::Schema => short(&node.id),
        Kind::Model => node.kind.as_deref().unwrap_or_default(),
    }
}

/// Returns the ids of the things within so many links of some of a target's things, whichever
/// way the links run, with those things themselves.
fn within(graph: &Graph, of: &HashSet<String>, steps: usize) -> HashSet<String> {
    let mut reached = of.clone();
    for _ in 0..steps {
        let mut next = Vec::new();
        for link in &graph.links {
            match (reached.contains(&link.from), reached.contains(&link.to)) {
                (true, false) => next.push(link.to.clone()),
                (false, true) => next.push(link.from.clone()),
                _ => {}
            }
        }
        if next.is_empty() {
            break;
        }
        reached.extend(next);
    }
    reached
}

/// The classes there are, each with the class it is a kind of, by name.
struct Kinds(Vec<(String, String)>);

impl Kinds {
    /// Reads them from the schemas a target is written in.
    fn of(kernel: &mut Kernel, target: &Target) -> Result<Kinds, Error> {
        let rows = kernel.select(target, KINDS)?.rows.into_iter();
        let named = |row: Vec<Option<String>>| {
            let mut cells = row.into_iter().flatten();
            let (class, of) = (cells.next()?, cells.next()?);
            Some((short(&class).to_string(), short(&of).to_string()))
        };
        Ok(Kinds(rows.filter_map(named).collect()))
    }

    /// Returns a class with every kind of it, however far down.
    fn with_kinds_of<'a>(&'a self, class: &'a str) -> HashSet<&'a str> {
        let mut all = HashSet::from([class]);
        loop {
            let kinds = self.0.iter().filter(|(_, of)| all.contains(of.as_str()));
            let found: Vec<&str> = kinds.map(|(class, _)| class.as_str()).collect();
            let before = all.len();
            all.extend(found);
            if all.len() == before {
                return all;
            }
        }
    }
}

/// What a form finds as it reads a target: the links by each end, and what was named that
/// nothing answers to.
struct Reading<'a> {
    kind: Kind,
    whole: &'a Whole,
    /// Each link's name with the thing it leaves.
    leaves: HashSet<(&'a str, &'a str)>,
    /// Each link's name with the thing it arrives at.
    arrives: HashSet<(&'a str, &'a str)>,
}

impl<'a> Reading<'a> {
    fn of(kind: Kind, whole: &'a Whole) -> Reading<'a> {
        let named = whole.graph.links.iter().filter_map(|link| {
            let name = link.label.as_deref()?;
            Some((name, link.from.as_str(), link.to.as_str()))
        });
        let (mut leaves, mut arrives) = (HashSet::new(), HashSet::new());
        for (name, from, to) in named {
            leaves.insert((name, from));
            arrives.insert((name, to));
        }
        Reading {
            kind,
            whole,
            leaves,
            arrives,
        }
    }

    /// Whether a thing has a link, at the end that is said.
    fn has(&self, node: &Node, linked: &Linked) -> bool {
        let at = (bare(&linked.link), node.id.as_str());
        match linked.end {
            End::Leaves => self.leaves.contains(&at),
            End::Arrives => self.arrives.contains(&at),
            End::Either => self.leaves.contains(&at) || self.arrives.contains(&at),
        }
    }

    /// Whether a thing's name, or anything it says, holds some text. `text` is in small letters.
    fn says(&self, node: &Node, text: &str) -> bool {
        let holds = |said: &str| said.to_lowercase().contains(text);
        let name = self.whole.name.get(&node.id).unwrap_or(&node.label);
        holds(name) || holds(short(&node.id)) || node.rows.iter().any(|row| holds(&row.value))
    }

    /// Whether a thing is in one of some packages.
    fn is_in(&self, node: &Node, packages: &[String]) -> bool {
        let package = self.whole.package.get(&node.id);
        package.is_some_and(|package| packages.contains(package))
    }
}

impl Form {
    /// Reads which things of a target the form keeps, and what it names that nothing answers to.
    fn kept(&self, kernel: &mut Kernel, target: &Target, whole: &Whole) -> Result<Chosen, Error> {
        let reading = Reading::of(target.kind, whole);
        let nodes = &whole.graph.nodes;
        let mut warnings = Vec::new();

        let kinds = Kinds::of(kernel, target)?;
        let mut classes: HashSet<&str> = HashSet::new();
        for class in &self.classes {
            let wanted = kinds.with_kinds_of(bare(class));
            if !nodes
                .iter()
                .any(|node| wanted.contains(class_of(target.kind, node)))
            {
                warnings.push(format!("Nothing here is a `{}`.", bare(class)));
            }
            classes.extend(wanted);
        }
        for package in &self.packages {
            if !nodes
                .iter()
                .any(|node| reading.is_in(node, std::slice::from_ref(package)))
            {
                warnings.push(format!("Nothing here is in a package called `{package}`."));
            }
        }
        for linked in self.has.iter().chain(&self.lacks) {
            if !nodes.iter().any(|node| reading.has(node, linked)) {
                let name = bare(&linked.link);
                warnings.push(format!("Nothing here has a link called `{name}`."));
            }
        }
        let near = self.near(target, &whole.graph)?;
        let text = self.says.as_deref().map(str::to_lowercase);
        let text = text.filter(|text| !text.is_empty());

        let keeps = |node: &&Node| {
            (self.classes.is_empty() || classes.contains(class_of(reading.kind, node)))
                && (self.packages.is_empty() || reading.is_in(node, &self.packages))
                && text.as_ref().is_none_or(|text| reading.says(node, text))
                && self.has.iter().all(|linked| reading.has(node, linked))
                && !self.lacks.iter().any(|linked| reading.has(node, linked))
                && near.as_ref().is_none_or(|near| near.contains(&node.id))
        };
        Ok(Chosen {
            things: nodes
                .iter()
                .filter(keeps)
                .map(|node| node.id.clone())
                .collect(),
            warnings,
            ..Chosen::default()
        })
    }

    /// Returns the things near the one the form names, when it names one.
    fn near(&self, target: &Target, graph: &Graph) -> Result<Option<HashSet<String>>, Error> {
        let Some(said) = self.near.as_deref().filter(|said| !said.is_empty()) else {
            return Ok(None);
        };
        let Some(thing) = named(graph, said) else {
            return Err(Error::NotFound(format!(
                "there is nothing called `{said}` in {target} to stay near. `contents` lists what \
                 there is."
            )));
        };
        let steps = self.steps.map_or(1, |reach| reach.0);
        Ok(Some(within(
            graph,
            &HashSet::from([thing.id.clone()]),
            steps,
        )))
    }
}

/// What a query answered, as the view Rows lists it.
#[derive(Debug, Clone)]
pub struct Answer {
    /// The variables, in the order the query names them.
    pub variables: Vec<String>,
    /// Which of the variables holds the things that are kept.
    pub thing: usize,
    /// A row for each solution, a cell for each variable: text, with ids in full.
    pub rows: Vec<Vec<Option<String>>>,
}

/// What a selection kept of one target, in one version.
#[derive(Debug, Clone, Default)]
pub struct Chosen {
    /// The ids of the things kept.
    things: HashSet<String>,
    /// The ids of the things drawn around them, faded: their setting.
    setting: HashSet<String>,
    /// The links kept, where the selection says which: a viewpoint's. `None` keeps every link
    /// between things that are kept.
    links: Option<HashSet<LinkName>>,
    /// How many things the target holds in all.
    of: usize,
    /// What may mean the selection is not what was meant.
    warnings: Vec<String>,
    /// What a query answered, when the selection is one.
    answer: Option<Answer>,
}

/// Reads which things a query keeps: those its rows name under `?e`, or under its first variable.
fn answered(kernel: &mut Kernel, target: &Target, query: &str) -> Result<Chosen, Error> {
    let found = kernel.query(target, query)?;
    let Answered::Rows {
        variables,
        mut rows,
    } = found.answered
    else {
        return Err(Error::Invalid(
            "a selection needs a SELECT, which names things; this is an ASK, which answers yes or \
             no. Use `query` to ask it."
                .into(),
        ));
    };
    let is_thing = |variable: &String| variable.trim_start_matches('?') == THING;
    let thing = variables.iter().position(is_thing).unwrap_or(0);
    let cell = |row: &Vec<Option<String>>| row.get(thing).cloned().flatten();
    let mut warnings = found.warnings;
    if rows.len() > ROWS {
        let all = rows.len();
        warnings.push(format!(
            "The query answered {all} rows. Rows lists the first {ROWS}."
        ));
    }
    let things = rows.iter().filter_map(cell).collect();
    rows.truncate(ROWS);
    Ok(Chosen {
        things,
        warnings,
        answer: Some(Answer {
            variables,
            thing,
            rows,
        }),
        ..Chosen::default()
    })
}

/// Reads which things and links one of Gulliver's viewpoints keeps.
fn through(kernel: &mut Kernel, target: &Target, viewpoint: &str) -> Result<Chosen, Error> {
    let seen = kernel.through(target, viewpoint)?;
    let named = |link: crate::kernel::SeenLink| {
        // Between a schema's classes, `extends` is a link with no name.
        let name = (link.name != "extends").then(|| short(&link.name).to_string());
        (link.from, link.to, name)
    };
    Ok(Chosen {
        things: seen.things.into_iter().map(|thing| thing.id).collect(),
        links: Some(seen.links.into_iter().map(named).collect()),
        ..Chosen::default()
    })
}

impl Chosen {
    /// Reads which things of a target a selection keeps, as one version of the library has it,
    /// with the things within `around` links of them as their setting.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the target, the viewpoint or the thing to stay near is not there,
    /// and [`Error::Invalid`] when Gulliver cannot run the query, or it is an ASK.
    pub fn of(
        kernel: &mut Kernel,
        target: &Target,
        select: &Select,
        around: Option<Reach>,
    ) -> Result<Chosen, Error> {
        let whole = in_full(kernel, target)?;
        let mut kept = match select {
            Select::Form(form) => form.kept(kernel, target, &whole)?,
            Select::Query(query) => answered(kernel, target, query)?,
            Select::Viewpoint(viewpoint) => through(kernel, target, viewpoint)?,
        };
        let there: HashSet<&String> = whole.graph.nodes.iter().map(|node| &node.id).collect();
        let named = kept.things.len();
        kept.things.retain(|id| there.contains(id));
        if named > 0 && kept.things.is_empty() && kept.answer.is_some() {
            kept.warnings.push(format!(
                "The query answered, but nothing it names under `?{THING}` (or its first \
                 variable) is a thing of {target}."
            ));
        }
        kept.of = there.len();
        let steps = around.map_or(0, |reach| reach.0);
        kept.setting = within(&whole.graph, &kept.things, steps);
        kept.setting.retain(|id| !kept.things.contains(id));
        Ok(kept)
    }

    /// Whether a thing is one of those kept.
    pub fn holds(&self, id: &str) -> bool {
        self.things.contains(id)
    }

    /// Returns what a query answered, when the selection is one.
    pub fn answer(&self) -> Option<&Answer> {
        self.answer.as_ref()
    }

    /// Says how much was kept, for the answer of `view`.
    pub fn selected(&self) -> Selected {
        Selected {
            kept: self.things.len(),
            of: self.of,
            around: self.setting.len(),
            warnings: self.warnings.clone(),
        }
    }

    /// Leaves of everything in a target only the things kept, and the links between them.
    pub fn alone(&self, whole: &mut Whole) {
        whole.graph.nodes.retain(|node| self.holds(&node.id));
        self.leave_links(&mut whole.graph);
    }

    /// Leaves of everything in a target only the things kept and their setting, which is faded:
    /// how a picture shows a selection. A link is kept when one of its ends is a thing kept.
    pub fn in_its_setting(&self, whole: &mut Whole) {
        let nodes = &mut whole.graph.nodes;
        nodes.retain(|node| self.holds(&node.id) || self.setting.contains(&node.id));
        for node in nodes.iter_mut().filter(|node| !self.holds(&node.id)) {
            node.faded = true;
        }
        self.leave_links(&mut whole.graph);
    }

    /// Leaves the links between the things that are left, where one end at least is a thing
    /// kept, and the selection keeps the link. A class's property that holds another class is
    /// part of the class, and stays with it.
    fn leave_links(&self, graph: &mut Graph) {
        let left: HashSet<&String> = graph.nodes.iter().map(|node| &node.id).collect();
        let stays = |link: &Link| {
            let between = left.contains(&link.from) && left.contains(&link.to);
            let of_kept = self.holds(&link.from) || self.holds(&link.to);
            let chosen = match &self.links {
                Some(links) => link.from_row || links.contains(&link_name(link)),
                None => true,
            };
            between && of_kept && chosen
        };
        let links = std::mem::take(&mut graph.links);
        graph.links = links.into_iter().filter(stays).collect();
    }
}

/// How much a selection kept: part of what `view` answers when it was given one.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Selected {
    /// How many things were kept.
    pub kept: usize,
    /// How many things there are in all.
    pub of: usize,
    /// How many more are shown around them, faded, in a picture.
    pub around: usize,
    /// What may mean the selection is not what was meant: a name that nothing answers to, or
    /// what Gulliver says of a query.
    pub warnings: Vec<String>,
}

/// One of Gulliver's viewpoints, as a selection can name it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct OfferedViewpoint {
    /// Its id, as `select` takes it.
    pub id: String,
    /// What a person reads for it.
    pub title: String,
    /// What it is for, as its file says.
    pub about: Option<String>,
    /// How many things it keeps.
    pub things: usize,
    /// How many links between them it keeps.
    pub links: usize,
}

/// What `selectable` answers: what a selection of one schema or model can name. The page's
/// filter is filled from this, and holds no list of its own.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Selectable {
    /// The target that was asked about.
    pub target: String,
    /// How many things it holds in all.
    pub things: usize,
    /// The classes a form can name, each with its package.
    pub classes: Vec<OfferedClass>,
    /// The packages a form can name.
    pub packages: Vec<String>,
    /// The names of the links its things have.
    pub links: Vec<String>,
    /// Gulliver's viewpoints that apply to it.
    pub viewpoints: Vec<OfferedViewpoint>,
}

/// Says what a selection of one schema or model can name.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when
/// Gulliver cannot read it.
pub fn selectable(kernel: &mut Kernel, target: &Target) -> Result<Selectable, Error> {
    let whole = in_full(kernel, target)?;
    let classes = offers::classes_of(kernel, target)?;
    let packages: BTreeSet<&String> = classes.iter().map(|class| &class.package).collect();
    let links: BTreeSet<&String> = whole
        .graph
        .links
        .iter()
        .flat_map(|link| &link.label)
        .collect();
    let offered = |viewpoint: crate::kernel::SeenViewpoint| OfferedViewpoint {
        title: viewpoint.title.unwrap_or_else(|| viewpoint.id.clone()),
        id: viewpoint.id,
        about: viewpoint.about,
        things: viewpoint.things,
        links: viewpoint.links,
    };
    Ok(Selectable {
        target: target.to_string(),
        things: whole.graph.nodes.len(),
        packages: packages.into_iter().cloned().collect(),
        links: links.into_iter().cloned().collect(),
        viewpoints: kernel
            .viewpoints(target)?
            .into_iter()
            .map(offered)
            .collect(),
        classes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(from: &str, to: &str) -> Link {
        Link {
            kind: bench_view::LinkKind::Reference,
            from: from.into(),
            to: to.into(),
            label: None,
            from_row: false,
            mark: None,
            back: false,
        }
    }

    fn graph() -> Graph {
        let node = |id: &str| Node {
            id: id.into(),
            ..Node::default()
        };
        Graph {
            title: String::new(),
            nodes: ["a", "b", "c", "d"].map(node).into(),
            links: vec![link("a", "b"), link("b", "c"), link("c", "d")],
        }
    }

    #[test]
    fn within_reaches_so_many_links_whichever_way_they_run() {
        let from = HashSet::from(["b".to_string()]);
        let ids = |steps| {
            let mut ids: Vec<String> = within(&graph(), &from, steps).into_iter().collect();
            ids.sort();
            ids.join("")
        };
        assert_eq!(ids(0), "b");
        assert_eq!(ids(1), "abc");
        assert_eq!(ids(9), "abcd");
    }

    #[test]
    fn a_class_stands_for_every_kind_of_it() {
        let kinds = Kinds(vec![
            ("Clinic".into(), "Service".into()),
            ("Late".into(), "Clinic".into()),
            ("Staff".into(), "Thing".into()),
        ]);
        let mut all: Vec<&str> = kinds.with_kinds_of("Service").into_iter().collect();
        all.sort_unstable();
        assert_eq!(all, ["Clinic", "Late", "Service"]);
    }

    #[test]
    fn a_name_is_read_however_it_is_written() {
        assert_eq!(bare("Service"), "Service");
        assert_eq!(bare("phase:Service"), "Service");
        assert_eq!(bare("https://example.org/schema/phase#Service"), "Service");
    }

    #[test]
    fn a_setting_is_faded_and_its_own_links_are_left_out() {
        let kept = Chosen {
            things: HashSet::from(["b".to_string()]),
            setting: HashSet::from(["a".to_string(), "c".to_string()]),
            ..Chosen::default()
        };
        let mut whole = Whole {
            graph: graph(),
            package: Default::default(),
            name: Default::default(),
        };
        kept.in_its_setting(&mut whole);
        let faded: Vec<bool> = whole.graph.nodes.iter().map(|node| node.faded).collect();
        assert_eq!(faded, [true, false, true]);
        assert_eq!(whole.graph.links.len(), 2);
    }
}
