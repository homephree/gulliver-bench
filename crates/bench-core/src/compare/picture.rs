//! A comparison on a picture: each thing and link that was added or changed is marked, and what
//! was removed is drawn in from the version compared against.

use super::comparison::Comparison;
use super::said::Said;
use crate::views;
use bench_view::{Change, Graph, Link, Node};
use std::collections::{HashMap, HashSet};

/// The version a picture is compared against: the same view of it, and what became of each
/// thing between it and the version on screen.
#[derive(Debug, Default)]
pub struct Before {
    /// The view as the other version resolves it. Empty when it has no such target, or nothing
    /// for the view to start from.
    pub graph: Graph,
    /// Which package each of its things is in.
    pub package: HashMap<String, String>,
    /// What became of each thing between it and the version on screen.
    pub comparison: Comparison,
}

impl Before {
    /// Reads the version a picture is compared against, and sets what its things say beside
    /// what `after` says: the same target as the version on screen reads it.
    pub fn read(scene: views::Scene, after: &Said) -> Before {
        let target = scene.ask.target.clone();
        let said = Said::of(scene.kernel, &target).unwrap_or_default();
        let (graph, package) = views::resolved(scene).unwrap_or_default();
        Before {
            graph,
            package,
            comparison: Comparison::between(&said, after),
        }
    }
}

/// How a link is known from one version to the other: its two ends and its name.
type LinkName<'a> = (&'a str, &'a str, Option<&'a str>);

fn link_name(link: &Link) -> LinkName<'_> {
    (&link.from, &link.to, link.label.as_deref())
}

/// Puts a removed thing into the boxes of a picture, inside the box that held it if that is
/// still drawn. Gives the thing back when its holder is not among them.
fn put_inside(nodes: &mut Vec<Node>, holder: &str, mut thing: Node) -> Option<Node> {
    for node in nodes {
        if node.id == holder {
            node.children.push(thing);
            return None;
        }
        thing = put_inside(&mut node.children, holder, thing)?;
    }
    Some(thing)
}

/// Marks a picture with a comparison: each thing that was added or changed, each link that was
/// added, and, drawn in from the version compared against, the things and links that were
/// removed.
pub fn mark(graph: &mut Graph, before: &Before) {
    fn mark_each(nodes: &mut [Node], comparison: &Comparison) {
        for node in nodes {
            node.mark = comparison.change(&node.id);
            mark_each(&mut node.children, comparison);
        }
    }
    mark_each(&mut graph.nodes, &before.comparison);

    let mut drawn: HashSet<String> = HashSet::new();
    graph.walk(&mut |node| {
        drawn.insert(node.id.clone());
    });
    fn removed<'a>(
        nodes: &'a [Node],
        holder: Option<&'a str>,
        found: &mut Vec<(Option<&'a str>, &'a Node)>,
    ) {
        for node in nodes {
            found.push((holder, node));
            removed(&node.children, Some(&node.id), found);
        }
    }
    let mut were = Vec::new();
    removed(&before.graph.nodes, None, &mut were);
    for (holder, node) in were {
        let gone = before.comparison.change(&node.id) == Some(Change::Removed);
        if !gone || !drawn.insert(node.id.clone()) {
            continue;
        }
        let thing = Node {
            children: Vec::new(),
            mark: Some(Change::Removed),
            ..node.clone()
        };
        let outside = match holder {
            Some(holder) => put_inside(&mut graph.nodes, holder, thing),
            None => Some(thing),
        };
        graph.nodes.extend(outside);
    }

    let were: HashSet<LinkName> = before.graph.links.iter().map(link_name).collect();
    let mut are: HashSet<(String, String, Option<String>)> = HashSet::new();
    for link in &mut graph.links {
        if !were.contains(&link_name(link)) {
            link.mark = Some(Change::Added);
        }
        are.insert((link.from.clone(), link.to.clone(), link.label.clone()));
    }
    let gone = |link: &&Link| {
        let name = (link.from.clone(), link.to.clone(), link.label.clone());
        !are.contains(&name) && drawn.contains(&link.from) && drawn.contains(&link.to)
    };
    let taken_away = before.graph.links.iter().filter(gone).map(|link| Link {
        mark: Some(Change::Removed),
        ..link.clone()
    });
    graph.links.extend(taken_away.collect::<Vec<Link>>());
}
