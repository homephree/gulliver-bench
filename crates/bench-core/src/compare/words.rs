//! A comparison in words: the text and the tables, marked with what was added, changed and
//! removed. Which things differ is the [`Comparison`]'s to say, and nothing here decides it. The
//! same view of the version compared from supplies the words of what is gone, so that they can
//! be listed in beside what is there now.

use super::comparison::{Comparison, ThingCompared, What};
use crate::views::{TableOf, TableRow, Tables, Text, TextSection, TextThing};
use bench_view::Change;
use std::collections::HashMap;

/// Finds the entries of `after` that `before` has not, and those of `before` that `after` has
/// not, by what `same` says is the same entry. The first are marked as added; the second are
/// given back marked as removed, to be listed with them.
fn set_beside<T: Clone>(
    after: &mut [T],
    before: &[T],
    same: impl Fn(&T, &T) -> bool,
    mark: impl Fn(&mut T, Change),
) -> Vec<T> {
    for entry in after.iter_mut() {
        if !before.iter().any(|was| same(was, entry)) {
            mark(entry, Change::Added);
        }
    }
    let gone = before
        .iter()
        .filter(|was| !after.iter().any(|entry| same(was, entry)));
    let mut removed: Vec<T> = gone.cloned().collect();
    for entry in &mut removed {
        mark(entry, Change::Removed);
    }
    removed
}

/// Marks the lines and links of a thing that changed: those only this version has, and, listed
/// in with them, those only the other version has. `was` is the thing as that version words it.
fn mark_lines(thing: &mut TextThing, was: &TextThing) {
    let gone = set_beside(
        &mut thing.says,
        &was.says,
        |was, now| (&was.name, &was.value) == (&now.name, &now.value),
        |line, change| line.change = Some(change),
    );
    thing.says.extend(gone);
    let gone = set_beside(
        &mut thing.links,
        &was.links,
        |was, now| (&was.name, &was.to) == (&now.name, &now.to),
        |link, change| link.change = Some(change),
    );
    thing.links.extend(gone);
    thing.was_name = (thing.name != was.name).then(|| was.name.clone());
}

/// Gathers the things of a text by their ids, each with the name of its package.
fn things_of(text: Option<Text>) -> HashMap<String, (String, TextThing)> {
    let packages = text.into_iter().flat_map(|text| text.sections);
    let things = packages.flat_map(|package| {
        let name = package.title;
        let things = package.things.into_iter();
        things.map(move |thing| (thing.id.clone(), (name.clone(), thing)))
    });
    things.collect()
}

/// Lists a thing into the package of a text that it belongs to, in name order. A package the
/// text has not is added for it.
fn list_in(text: &mut Text, package: String, thing: TextThing) {
    let at = text
        .sections
        .iter()
        .position(|known| known.title == package);
    let at = at.unwrap_or_else(|| {
        let things = Vec::new();
        text.sections.push(TextSection {
            title: package,
            things,
        });
        text.sections.len() - 1
    });
    let things = &mut text.sections[at].things;
    things.push(thing);
    things.sort_by(|a, b| a.name.cmp(&b.name));
}

/// Returns the things a comparison says were removed.
fn removed(comparison: &Comparison) -> impl Iterator<Item = &ThingCompared> {
    let things = comparison.things().iter();
    things.filter(|thing| thing.change == Change::Removed)
}

/// Marks a text with a comparison: each thing with what became of it; of a thing that changed,
/// the lines that differ; and, listed in their packages, the things that were removed. `before`
/// is the same text of the version compared from, or `None` when that version has no such
/// target.
pub fn mark_text(text: &mut Text, before: Option<Text>, comparison: &Comparison) {
    let mut before = things_of(before);
    let things = text.sections.iter_mut();
    for thing in things.flat_map(|package| &mut package.things) {
        thing.change = comparison.change(&thing.id);
        if let (Some(Change::Changed), Some((_, was))) = (thing.change, before.get(&thing.id)) {
            mark_lines(thing, was);
        }
    }
    for gone in removed(comparison) {
        if let Some((package, mut thing)) = before.remove(&gone.id) {
            thing.change = Some(Change::Removed);
            list_in(text, package, thing);
        }
    }
}

/// Says of each thing of a text what became of it, and no more: no line is marked and nothing
/// that was removed is listed in.
pub fn sign_text(text: &mut Text, comparison: &Comparison) {
    let things = text.sections.iter_mut();
    for thing in things.flat_map(|package| &mut package.things) {
        thing.change = comparison.change(&thing.id);
    }
}

/// Leaves in a marked text only the things that differ, and the packages that have any.
pub fn only_changed(text: &mut Text) {
    for package in &mut text.sections {
        package.things.retain(|thing| thing.change.is_some());
    }
    text.sections.retain(|package| !package.things.is_empty());
}

/// A row of the version compared from, with the columns of the table it is in.
#[derive(Clone, Copy)]
struct Was<'a> {
    columns: &'a [String],
    row: &'a TableRow,
}

impl<'a> Was<'a> {
    /// Finds a row among tables of the version compared from, by what `is_it` says.
    fn among(tables: &'a [TableOf], is_it: impl Fn(&TableRow) -> bool) -> Option<Was<'a>> {
        tables.iter().find_map(|table| {
            let row = table.rows.iter().find(|row| is_it(row))?;
            let columns = &table.columns;
            Some(Was { columns, row })
        })
    }

    /// Returns the row's cells set under another table's columns: empty where the row's own
    /// table has no such column.
    fn under(&self, columns: &[String]) -> Vec<String> {
        let cell = |column: &String| {
            let at = self.columns.iter().position(|known| known == column);
            let cell = at.and_then(|at| self.row.cells.get(at));
            cell.cloned().unwrap_or_default()
        };
        columns.iter().map(cell).collect()
    }

    /// Returns the row as one that was removed, under another table's columns.
    fn removed(&self, columns: &[String]) -> TableRow {
        TableRow {
            cells: self.under(columns),
            change: Some(Change::Removed),
            ..self.row.clone()
        }
    }
}

/// Gives a table the columns only the version compared from has, after its own, so that what was
/// removed can be shown under them.
fn widen(table: &mut TableOf, was: Option<&TableOf>) {
    let columns = was.into_iter().flat_map(|was| &was.columns);
    let extra: Vec<String> = columns
        .filter(|column| !table.columns.contains(column))
        .cloned()
        .collect();
    for row in &mut table.rows {
        row.cells.extend(extra.iter().map(|_| String::new()));
    }
    table.columns.extend(extra);
}

/// Marks a table of a model's elements: each row is an element, and the comparison says what
/// became of it. An element that changed gives its cells as they were; those that were removed
/// from this table are listed in.
fn mark_elements(table: &mut TableOf, before: &[TableOf], comparison: &Comparison) {
    for row in &mut table.rows {
        row.change = comparison.change(&row.id);
        let was = Was::among(before, |was| was.id == row.id);
        if let (Some(Change::Changed), Some(was)) = (row.change, was) {
            row.was = was.under(&table.columns);
            row.was_name = (was.row.name != row.name).then(|| was.row.name.clone());
        }
    }
    let Some(was) = before.iter().find(|was| was.name == table.name) else {
        return;
    };
    let gone = |row: &&TableRow| comparison.change(&row.id) == Some(Change::Removed);
    let columns = &was.columns;
    let listed_in = was.rows.iter().filter(gone).map(|row| Was { columns, row });
    let listed_in: Vec<TableRow> = listed_in.map(|was| was.removed(&table.columns)).collect();
    table.rows.extend(listed_in);
}

/// Marks a table of one class of a schema: each row is a property, and the comparison says of
/// the class which properties differ. A property that changed gives its cells as they were;
/// those the class no longer has are listed in.
fn mark_properties(table: &mut TableOf, was: Option<&TableOf>, class: &ThingCompared) {
    table.change = Some(class.change);
    if class.change == Change::Added {
        let rows = table.rows.iter_mut();
        rows.for_each(|row| row.change = Some(Change::Added));
        return;
    }
    let details = class.details.iter();
    for property in details.filter(|detail| detail.what == What::Property) {
        let named = |row: &TableRow| row.name == property.name;
        let was = was.and_then(|was| Was::among(std::slice::from_ref(was), named));
        match (table.rows.iter_mut().find(|row| named(row)), was) {
            (Some(row), Some(was)) => {
                row.change = Some(Change::Changed);
                row.was = was.under(&table.columns);
            }
            (Some(row), None) => row.change = Some(Change::Added),
            (None, Some(was)) => table.rows.push(was.removed(&table.columns)),
            (None, None) => {}
        }
    }
}

/// Lists in the tables that only the version compared from has, with the rows that were
/// removed: a class a schema no longer has, or a class a model no longer has elements of.
fn list_removed(tables: &mut Tables, before: Vec<TableOf>, comparison: &Comparison) {
    for mut table in before {
        if tables.tables.iter().any(|known| known.name == table.name) {
            continue;
        }
        let class = table.id.clone();
        let gone = |row: &TableRow| {
            let id = class.as_deref().unwrap_or(&row.id);
            comparison.change(id) == Some(Change::Removed)
        };
        table.rows.retain(gone);
        if table.rows.is_empty() {
            continue;
        }
        let rows = table.rows.iter_mut();
        rows.for_each(|row| row.change = Some(Change::Removed));
        table.change = class.map(|_| Change::Removed);
        tables.tables.push(table);
    }
}

/// Marks tables with a comparison: each row added, changed (with its cells as they were) or
/// removed. `before` is the same tables of the version compared from, or `None` when that
/// version has no such target.
pub fn mark_tables(tables: &mut Tables, before: Option<Tables>, comparison: &Comparison) {
    let before = before.map(|tables| tables.tables).unwrap_or_default();
    for table in &mut tables.tables {
        let was = before.iter().find(|was| was.name == table.name);
        widen(table, was);
        match table.id.clone() {
            None => mark_elements(table, &before, comparison),
            Some(class) => {
                if let Some(class) = comparison.of(&class) {
                    mark_properties(table, was, class);
                }
            }
        }
        table.rows.sort_by(|a, b| a.name.cmp(&b.name));
    }
    list_removed(tables, before, comparison);
    tables.tables.sort_by(|a, b| a.name.cmp(&b.name));
}

/// Says of each element's row, and of each table that is of a class of a schema, what became of
/// the thing it is of, and no more: no cell is marked and nothing that was removed is listed in.
pub fn sign_tables(tables: &mut Tables, comparison: &Comparison) {
    for table in &mut tables.tables {
        match &table.id {
            Some(class) => table.change = comparison.change(class),
            None => {
                let rows = table.rows.iter_mut();
                rows.for_each(|row| row.change = comparison.change(&row.id));
            }
        }
    }
}
