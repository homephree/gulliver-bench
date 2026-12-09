//! The trace: every path from one element of a model to another along the links, or everything
//! downstream of one.

use super::controls::{Choice, Colour, Control, Setting};
use super::{Scene, Show, View, named, reshape};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout};
use std::collections::HashSet;

/// The trace's row of the catalogue.
pub static VIEW: View = View {
    name: "trace",
    title: "Trace",
    of: &[Kind::Model],
    about: "Every path from one element to another along the links, or everything downstream \
            of one.",
    focus: true,
    controls: &[
        Setting::To,
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Right),
        Setting::Properties(false),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: what lies between the element in focus and the one the trace is to end at,
/// or everything downstream of the first. Where a trace may end is what can be reached from where
/// it starts, and comes with the picture as the choices of `to`.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    let all = scene.everything()?;
    let from = scene.focus("element")?;
    let start = named(&all, from)
        .map(|node| node.id.clone())
        .ok_or_else(|| Error::NotFound(format!("`{from}` is not in this model")))?;
    let reached = downstream(&all, &start, Way::Forwards);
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
    scene.choices.insert(Control::To, ends);
    let to = scene.ask.to.as_deref().filter(|to| !to.is_empty());
    traced(all, &start, to)
}

/// Which way along the links to go.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// From a link's start to its end.
    Forwards,
    /// From a link's end to its start.
    Backwards,
}

/// Returns what can be reached from `from` along the links, going one way. `from` is among it.
fn downstream(graph: &Graph, from: &str, way: Way) -> HashSet<String> {
    let mut seen: HashSet<String> = HashSet::from([from.to_string()]);
    let mut edge = vec![from.to_string()];
    while let Some(here) = edge.pop() {
        for link in &graph.links {
            let (a, b) = match way {
                Way::Forwards => (&link.from, &link.to),
                Way::Backwards => (&link.to, &link.from),
            };
            if *a == here && seen.insert(b.clone()) {
                edge.push(b.clone());
            }
        }
    }
    seen
}

/// Keeps what lies on a path along the links from `from` to `to`; with no `to`, everything that can be
/// reached from `from`. A link is kept when both its ends are.
///
/// # Errors
///
/// [`Error::NotFound`] when either end is not in the view, or no path joins them.
fn traced(graph: Graph, from: &str, to: Option<&str>) -> Result<Graph, Error> {
    let graph = reshape::flat(graph);
    let find = |said: &str| {
        named(&graph, said)
            .map(|node| node.id.clone())
            .ok_or_else(|| Error::NotFound(format!("`{said}` is not in this view")))
    };
    let mut kept = downstream(&graph, &find(from)?, Way::Forwards);
    if let Some(to) = to {
        let back = downstream(&graph, &find(to)?, Way::Backwards);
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

#[cfg(test)]
mod tests {
    use super::super::sample::{link, small};
    use super::*;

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
}
