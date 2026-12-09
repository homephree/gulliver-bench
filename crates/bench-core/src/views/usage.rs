//! Usage: each class of a schema with how many elements the models hold of it, and each property
//! with how many values. What nothing uses is drawn pale.

use super::controls::{Group, Setting};
use super::{Scene, Show, View};
use crate::Error;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use bench_view::{Direction, Graph, Layout, Node};
use std::collections::BTreeMap;

/// Usage's row of the catalogue.
pub static VIEW: View = View {
    name: "usage",
    title: "Usage",
    of: &[Kind::Schema],
    about: "Each class with how many elements the models hold of it, and each property with \
            how many values. What nothing uses is drawn pale.",
    focus: false,
    controls: &[
        Setting::Group(Group::Package),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Down),
        Setting::Properties(true),
        Setting::Links(true),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: every class, marked with how much the models written in the schema use it.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    let all = scene.everything()?;
    let usage = Usage::of(scene.kernel, &scene.ask.target)?;
    Ok(used(all, &usage))
}

/// Marks a schema's classes with how much the models use them: each class with its count of
/// elements, each property with its count of values, and what nothing uses drawn pale.
fn used(mut graph: Graph, usage: &Usage) -> Graph {
    fn mark(node: &mut Node, usage: &Usage) {
        if !node.grouping {
            let count = usage.classes.get(&node.id).copied().unwrap_or(0);
            node.kind = Some(if count == 1 {
                "1 element".into()
            } else {
                format!("{count} elements")
            });
            node.faded = count == 0;
            for row in &mut node.rows {
                let times = usage.properties.get(&row.name).copied().unwrap_or(0);
                row.value = format!("{}  ×{times}", row.value);
            }
        }
        node.children
            .iter_mut()
            .for_each(|child| mark(child, usage));
    }
    graph.nodes.iter_mut().for_each(|node| mark(node, usage));
    graph
}

/// How many elements a model holds of each class.
const COUNT_ELEMENTS: &str =
    "SELECT ?t (COUNT(DISTINCT ?e) AS ?n) WHERE { ?e a ?t . ?t a rdfs:Class } GROUP BY ?t";
/// How many values a model's elements have of each property.
const COUNT_VALUES: &str = "SELECT ?p (COUNT(*) AS ?n) WHERE { ?e ?p ?o . FILTER(?p != rdf:type) \
    FILTER EXISTS { ?e a ?t . ?t a rdfs:Class } } GROUP BY ?p";

/// How much of a schema the models written in it use.
#[derive(Default)]
struct Usage {
    /// How many elements there are of each class, by the class's id.
    classes: BTreeMap<String, usize>,
    /// How many values there are of each property, by the property's short name.
    properties: BTreeMap<String, usize>,
}

impl Usage {
    /// Counts how many elements of each class, and values of each property, the models written
    /// in a schema hold. A model that cannot be read is counted as holding nothing; the library
    /// says which those are.
    fn of(kernel: &mut Kernel, schema: &Target) -> Result<Usage, Error> {
        let models: Vec<Target> = kernel
            .listing()?
            .entries
            .into_iter()
            .filter(|listed| listed.target.kind == Kind::Model)
            .filter(|model| model.schemas.contains(&schema.id))
            .map(|model| model.target)
            .collect();
        let mut usage = Usage::default();
        for model in &models {
            for (class, count) in counts(kernel, model, COUNT_ELEMENTS) {
                *usage.classes.entry(class).or_default() += count;
            }
            for (property, count) in counts(kernel, model, COUNT_VALUES) {
                let name = short(&property).to_string();
                *usage.properties.entry(name).or_default() += count;
            }
        }
        Ok(usage)
    }
}

/// Runs one of the counting queries over a model: each row a name and how many. A model that
/// cannot be read has no rows.
fn counts(kernel: &mut Kernel, model: &Target, query: &str) -> Vec<(String, usize)> {
    let rows = kernel
        .select(model, query)
        .map(|table| table.rows)
        .unwrap_or_default();
    let counted = |row: Vec<Option<String>>| {
        let mut cells = row.into_iter();
        let (name, count) = (cells.next()??, cells.next()??);
        Some((name, count.parse().ok()?))
    };
    rows.into_iter().filter_map(counted).collect()
}

#[cfg(test)]
mod tests {
    use super::super::sample::thing;
    use super::*;
    use bench_view::Row;

    #[test]
    fn usage_counts_and_fades_what_nothing_uses() {
        let mut class = thing("s#Risk", "x");
        class.kind = None;
        class.rows.push(Row {
            name: "impact".into(),
            value: "string".into(),
            to: None,
            many: false,
        });
        let graph = Graph {
            title: "s".into(),
            nodes: vec![
                class,
                Node {
                    id: "s#Hub".into(),
                    label: "Hub".into(),
                    ..Default::default()
                },
            ],
            links: vec![],
        };
        let usage = Usage {
            classes: BTreeMap::from([("s#Risk".to_string(), 3)]),
            properties: BTreeMap::from([("impact".to_string(), 2)]),
        };
        let shown = used(graph, &usage);
        assert_eq!(
            (
                shown.nodes[0].kind.as_deref(),
                shown.nodes[0].faded,
                shown.nodes[0].rows[0].value.as_str()
            ),
            (Some("3 elements"), false, "string  ×2")
        );
        assert_eq!(
            (shown.nodes[1].kind.as_deref(), shown.nodes[1].faded),
            (Some("0 elements"), true)
        );
    }
}
