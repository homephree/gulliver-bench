//! The table: a model's elements as rows, a table for each class with a column for each property
//! and each link; a schema's properties as rows, a table for each class.

use super::budget::Over;
use super::text::{Names, link_name};
use super::whole::Whole;
use super::{Selected, Versions};
use super::{Show, View};
use crate::library::{Kind, Target};
use bench_view::{Change, Link, Node};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// The table's row of the catalogue.
pub static VIEW: View = View {
    name: "table",
    title: "Table",
    of: &[Kind::Schema, Kind::Model],
    about: "A model's elements as rows, a table for each class with a column for each property. \
            A schema's properties as rows, a table for each class.",
    focus: false,
    controls: &[],
    show: Show::Tables(tables),
};

/// A view as tables.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Tables {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    /// What the tables are of, for a person to read.
    pub title: String,
    /// What a row is, as a word: `element` or `property`.
    pub row: &'static str,
    /// The tables, in the order of their names.
    pub tables: Vec<TableOf>,
    /// Set where this stands in for a picture that was over the budget and is listed instead: a
    /// table for each package or class, each thing with how many links go in and out.
    pub over: Option<Over>,
    /// Which version this is of, and what it is set beside. Rows say what became of them.
    pub versions: Versions,
    /// How much the selection kept, when the view was given one.
    pub selected: Option<Selected>,
}

/// One table: the elements of a class, or the properties of a class.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TableOf {
    /// The class the table is of, by name.
    pub name: String,
    /// The class's id, where the class is a thing of this target and can be selected.
    pub id: Option<String>,
    /// What each column after the first is of.
    pub columns: Vec<String>,
    /// The rows, in name order.
    pub rows: Vec<TableRow>,
    /// In a comparison, for a table of one class of a schema: what became of the class.
    pub change: Option<Change>,
}

/// One row of a table.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TableRow {
    /// The id of the thing to select for this row: the element, or the class a property is of.
    pub id: String,
    /// The first cell: the element's name, or the property's.
    pub name: String,
    /// A cell for each of the table's columns. Empty where the row says nothing.
    pub cells: Vec<String>,
    /// In a comparison: what became of the row. A row that is the same in both has none.
    pub change: Option<Change>,
    /// For a row that changed: its cells as the other version has them, one for each column.
    pub was: Vec<String>,
    /// In a comparison: the name it had in the other version, when that was another name.
    pub was_name: Option<String>,
}

/// Answers a target as tables.
fn tables(whole: &Whole, target: &Target) -> Tables {
    let (row, mut tables) = match target.kind {
        Kind::Schema => ("property", of_classes(whole)),
        Kind::Model => ("element", by_class(whole)),
    };
    tables.sort_by(|a, b| a.name.cmp(&b.name));
    Tables {
        target: target.to_string(),
        view: VIEW.name,
        title: format!("{} of {}", VIEW.title, target.id),
        row,
        tables,
        over: None,
        versions: Versions::default(),
        selected: None,
    }
}

/// Makes a table for each class of a schema: a row for each of its properties.
fn of_classes(whole: &Whole) -> Vec<TableOf> {
    let table = |class: &Node| TableOf {
        name: class.label.clone(),
        id: Some(class.id.clone()),
        change: None,
        columns: vec!["Holds".to_string(), "Several".to_string()],
        rows: class
            .rows
            .iter()
            .map(|property| TableRow {
                id: class.id.clone(),
                name: property.name.clone(),
                cells: vec![
                    property.value.clone(),
                    if property.many { "yes" } else { "" }.to_string(),
                ],
                change: None,
                was: Vec::new(),
                was_name: None,
            })
            .collect(),
    };
    whole.graph.nodes.iter().map(table).collect()
}

/// Makes a table for each class of a model's elements: a row for each element, a column for each
/// property any of them has, then one for each link any of them has.
fn by_class(whole: &Whole) -> Vec<TableOf> {
    let names = Names::of(&whole.graph, &whole.name);
    let mut classes: BTreeMap<&str, Vec<&Node>> = BTreeMap::new();
    for element in &whole.graph.nodes {
        let class = element.kind.as_deref().unwrap_or_default();
        classes.entry(class).or_default().push(element);
    }
    let table = |(class, elements): (&str, Vec<&Node>)| {
        let leaving = |element: &Node| -> Vec<&Link> {
            let links = whole.graph.links.iter();
            links.filter(|link| link.from == element.id).collect()
        };
        let properties: BTreeSet<&str> = elements
            .iter()
            .flat_map(|element| element.rows.iter().map(|row| row.name.as_str()))
            .collect();
        let links: BTreeSet<String> = elements
            .iter()
            .flat_map(|element| leaving(element).into_iter().map(link_name))
            .collect();
        let row = |element: &&Node| {
            let said = |property: &&str| {
                let row = element.rows.iter().find(|row| row.name == *property);
                row.map(|row| row.value.clone()).unwrap_or_default()
            };
            let reached = |name: &String| {
                let ends = leaving(element).into_iter();
                let named = ends.filter(|link| link_name(link) == *name);
                let to: Vec<&str> = named.map(|link| names.name(&link.to)).collect();
                to.join("; ")
            };
            TableRow {
                id: element.id.clone(),
                name: names.name(&element.id).to_string(),
                cells: properties
                    .iter()
                    .map(said)
                    .chain(links.iter().map(reached))
                    .collect(),
                change: None,
                was: Vec::new(),
                was_name: None,
            }
        };
        let mut rows: Vec<TableRow> = elements.iter().map(row).collect();
        rows.sort_by(|a, b| a.name.cmp(&b.name));
        let columns = properties.iter().map(|name| (*name).to_string());
        TableOf {
            name: class.to_string(),
            id: None,
            change: None,
            columns: columns.chain(links.iter().cloned()).collect(),
            rows,
        }
    };
    classes.into_iter().map(table).collect()
}
