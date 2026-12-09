//! Ways of making one view's data from another's: taking things out of their containers, keeping
//! what is near a thing, gathering things into containers, and shutting containers. They know
//! nothing of Gulliver or of which view wants them.

use super::named;
use crate::Error;
use crate::library::NO_PACKAGE;
use bench_view::{Graph, Link, LinkKind, Node};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Takes every thing out of its container: one flat list.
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

/// Keeps one thing and what is within `depth` links of it, either way along the links that
/// `follow` allows.
///
/// # Errors
///
/// [`Error::NotFound`] when `focus` names nothing in the view.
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

/// Gathers the things of one package together, in a container named for the package; those with none last,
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

/// Gathers the elements of one class together, in a container named for the class.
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

/// Returns each element's class, by the element's id: what [`by_class`] groups by, read before it
/// takes the class off each element.
pub fn classes(graph: &Graph) -> HashMap<String, String> {
    graph
        .things()
        .into_iter()
        .map(|node| (node.id.clone(), node.kind.clone().unwrap_or_default()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::containment::contained;
    use super::super::sample::{link, small};
    use super::*;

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
}
