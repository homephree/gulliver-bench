//! The matrix: which of these link to which of those, as a grid of words and not a picture.

use super::{Show, Versions, View, whole};
use crate::Error;
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use bench_view::LinkKind;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use ts_rs::TS;

/// The matrix's row of the catalogue.
pub static VIEW: View = View {
    name: "matrix",
    title: "Matrix",
    of: &[Kind::Schema, Kind::Model],
    about: "Which of these link to which of those, as a grid.",
    focus: false,
    controls: &[],
    show: Show::Grid(matrix),
};

/// A view as a grid of words.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Grid {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    /// What the grid is of, for a person to read.
    pub title: String,
    /// What each row is of, from the top.
    pub rows: Vec<String>,
    /// What each column is of, from the left.
    pub columns: Vec<String>,
    /// A row of cells for each of `rows`, with a cell for each of `columns`.
    pub cells: Vec<Vec<String>>,
    /// What a cell says, as a sentence.
    pub what: &'static str,
    /// Which version this is of, and what it is set beside. The cells of a grid are not marked:
    /// what differs is listed here, and its marking says `listed`.
    pub versions: Versions,
}

/// Answers which of these link to which of those, as a grid. For a schema, class by class, each
/// cell the properties that refer; for a model, class by class, each cell how many links there
/// are, by name.
///
/// # Errors
///
/// As [`whole()`]: the target is not on the library, or cannot be read.
fn matrix(kernel: &mut Kernel, target: &Target) -> Result<Grid, Error> {
    let of_schema = target.kind == Kind::Schema;
    let graph = whole(kernel, target, "name")?.graph;
    let of: HashMap<&str, String> = graph
        .nodes
        .iter()
        .map(|node| {
            (
                node.id.as_str(),
                if of_schema {
                    node.label.clone()
                } else {
                    node.kind.clone().unwrap_or_default()
                },
            )
        })
        .collect();
    let mut cells: BTreeMap<(String, String), BTreeMap<String, usize>> = BTreeMap::new();
    for link in graph
        .links
        .iter()
        .filter(|link| link.kind != LinkKind::Extends)
    {
        if let (Some(from), Some(to)) = (of.get(link.from.as_str()), of.get(link.to.as_str())) {
            *cells
                .entry((from.clone(), to.clone()))
                .or_default()
                .entry(link.label.clone().unwrap_or_default())
                .or_default() += 1;
        }
    }
    let rows: BTreeSet<&String> = cells.keys().map(|(from, _)| from).collect();
    let columns: BTreeSet<&String> = cells.keys().map(|(_, to)| to).collect();
    let said = |names: &BTreeMap<String, usize>| {
        names
            .iter()
            .map(|(name, count)| {
                if of_schema {
                    name.clone()
                } else {
                    format!("{name} {count}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let grid: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|column| {
                    cells
                        .get(&((*row).clone(), (*column).clone()))
                        .map(said)
                        .unwrap_or_default()
                })
                .collect()
        })
        .collect();
    let what = if of_schema {
        "the properties by which the class on the left refers to the class above"
    } else {
        "the links from elements of the class on the left to elements of the class above, by name, \
         with how many"
    };
    Ok(Grid {
        target: target.to_string(),
        view: VIEW.name,
        title: format!("{} of {}", VIEW.title, target.id),
        rows: rows.into_iter().cloned().collect(),
        columns: columns.into_iter().cloned().collect(),
        cells: grid,
        what,
        versions: Versions::default(),
    })
}
