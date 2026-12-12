//! Rows: what a query answers, as a table. It is the one view that is only of a selection: there
//! when `select` is a query, and saying how to give one when it is not.

use super::select::{Answer, Chosen};
use super::table::{TableOf, TableRow, Tables};
use super::whole::Whole;
use super::{Show, Versions, View};
use crate::Error;
use crate::library::{Kind, Target};
use std::collections::HashMap;

/// Rows' row of the catalogue.
pub static VIEW: View = View {
    name: "rows",
    title: "Rows",
    of: &[Kind::Schema, Kind::Model],
    about: "What a query answers: a row for each solution, a column for each variable. It is \
            there while the selection is a query.",
    focus: false,
    controls: &[],
    show: Show::Rows,
};

/// Lists what a query answered: the thing each row keeps first, then a column for each of the
/// query's other variables. A cell that is a thing of the target says its name.
///
/// # Errors
///
/// [`Error::Invalid`] when the selection is not a query, which says how to give one.
pub fn rows(kept: Option<&Chosen>, whole: &Whole, target: &Target) -> Result<Tables, Error> {
    let Some(answer) = kept.and_then(Chosen::answer) else {
        return Err(Error::Invalid(
            "Rows lists what a query answers. Give one as `select`: \
             {\"query\": \"SELECT ?e WHERE { … }\"}."
                .into(),
        ));
    };
    let Answer {
        variables,
        thing,
        rows,
    } = answer;
    let names: HashMap<&str, &str> = whole
        .graph
        .nodes
        .iter()
        .map(|node| {
            let name = whole.name.get(&node.id).unwrap_or(&node.label);
            (node.id.as_str(), name.as_str())
        })
        .collect();
    let said = |cell: &Option<String>| {
        let text = cell.as_deref().unwrap_or_default();
        names.get(text).copied().unwrap_or(text).to_string()
    };
    let others = |at: &usize| at != thing;
    let row = |cells: &Vec<Option<String>>| {
        let first = cells.get(*thing).cloned().flatten().unwrap_or_default();
        let rest = (0..cells.len()).filter(others).map(|at| said(&cells[at]));
        TableRow {
            name: said(&Some(first.clone())),
            // Only a thing of the target can be selected.
            id: names
                .get_key_value(first.as_str())
                .map_or("", |(id, _)| id)
                .to_string(),
            cells: rest.collect(),
            change: None,
            was: Vec::new(),
            was_name: None,
        }
    };
    let columns = (0..variables.len()).filter(others);
    let answered = TableOf {
        name: "What the query answers".to_string(),
        id: None,
        columns: columns.map(|at| variables[at].clone()).collect(),
        rows: rows.iter().map(row).collect(),
        change: None,
    };
    Ok(Tables {
        target: target.to_string(),
        view: VIEW.name,
        title: format!("{} of {}", VIEW.title, target.id),
        row: "thing",
        tables: vec![answered],
        over: None,
        versions: Versions::default(),
        selected: None,
    })
}
