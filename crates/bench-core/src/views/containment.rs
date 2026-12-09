//! Containment: a model's elements nested by one link. What the link joins is drawn one inside
//! the other.

use super::controls::{Choice, Colour, Control, Setting};
use super::{Scene, Show, View, reshape};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout, Node};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Containment's row of the catalogue.
pub static VIEW: View = View {
    name: "containment",
    title: "Containment",
    of: &[Kind::Model],
    about: "Elements nested by one link: what the link joins is drawn one inside the other.",
    focus: false,
    controls: &[
        Setting::Nest,
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Right),
        Setting::Properties(false),
        Setting::Links(true),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: everything, nested by the link chosen. Every link's name is a way to nest,
/// and comes with the picture as the choices of `nest`; they are listed before nesting takes the
/// nesting links away.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    let all = scene.everything()?;
    let names: BTreeSet<String> = all
        .links
        .iter()
        .filter_map(|link| link.label.clone())
        .collect();
    let by_name = |name: String| Choice {
        value: name.clone(),
        title: name,
    };
    scene
        .choices
        .insert(Control::Nest, names.into_iter().map(by_name).collect());
    Ok(
        match scene.ask.nest.as_deref().filter(|by| !by.is_empty()) {
            Some(by) => contained(all, by),
            None => all,
        },
    )
}

/// Nests elements by one link: what `a --by--> b` joins is drawn as b inside a. An element reached
/// twice sits in the first that holds it and keeps its other links; a loop is not followed.
pub(super) fn contained(graph: Graph, by: &str) -> Graph {
    let graph = reshape::flat(graph);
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

#[cfg(test)]
mod tests {
    use super::super::sample::{link, small};
    use super::*;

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
}
