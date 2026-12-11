//! A comparison in words: the text and the tables, marked with what was added, changed and
//! removed.

use crate::views::{TableOf, TableRow, Tables, Text, TextPackage, TextThing};
use bench_view::Change;
use std::collections::HashSet;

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

/// Marks one thing of a text with how it differs from the same thing in another version: its
/// lines and links that are new, and, listed in with them, those that are gone.
fn mark_thing(thing: &mut TextThing, before: &TextThing) {
    let gone = set_beside(
        &mut thing.says,
        &before.says,
        |was, now| (&was.name, &was.value) == (&now.name, &now.value),
        |line, change| line.change = Some(change),
    );
    thing.says.extend(gone);
    let gone = set_beside(
        &mut thing.links,
        &before.links,
        |was, now| (&was.name, &was.to) == (&now.name, &now.to),
        |link, change| link.change = Some(change),
    );
    thing.links.extend(gone);
    let lines = thing.says.iter().map(|line| line.change);
    let differs = lines
        .chain(thing.links.iter().map(|link| link.change))
        .any(|change| change.is_some());
    if thing.name != before.name {
        thing.was_name = Some(before.name.clone());
    }
    if differs || thing.was_name.is_some() || thing.class != before.class {
        thing.change = Some(Change::Changed);
    }
}

/// Marks a text with how it differs from the text of another version: each thing added or
/// changed, with the lines that differ, and, listed in their packages, the things removed.
/// `before` is `None` when the other version has no such target, and everything is then added.
pub fn mark_text(text: &mut Text, before: Option<Text>) {
    let before: Vec<(String, TextThing)> = before
        .into_iter()
        .flat_map(|text| text.packages)
        .flat_map(|package| {
            let name = package.name;
            package
                .things
                .into_iter()
                .map(move |thing| (name.clone(), thing))
        })
        .collect();
    let mut here: HashSet<String> = HashSet::new();
    for thing in text
        .packages
        .iter_mut()
        .flat_map(|package| &mut package.things)
    {
        here.insert(thing.id.clone());
        match before.iter().find(|(_, was)| was.id == thing.id) {
            Some((_, was)) => mark_thing(thing, was),
            None => thing.change = Some(Change::Added),
        }
    }
    for (package, mut thing) in before {
        if here.contains(&thing.id) {
            continue;
        }
        thing.change = Some(Change::Removed);
        let at = text.packages.iter().position(|known| known.name == package);
        let at = at.unwrap_or_else(|| {
            text.packages.push(TextPackage {
                name: package,
                things: Vec::new(),
            });
            text.packages.len() - 1
        });
        let things = &mut text.packages[at].things;
        things.push(thing);
        things.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

/// Leaves in a marked text only the things that differ, and the packages that have any.
pub fn only_changed(text: &mut Text) {
    for package in &mut text.packages {
        package.things.retain(|thing| thing.change.is_some());
    }
    text.packages.retain(|package| !package.things.is_empty());
}

/// Returns what a row of a table is known by from one version to the other: in a table that is
/// of one class of a schema, its property's name; in a table of elements, the element's id.
fn row_key<'a>(table: &TableOf, row: &'a TableRow) -> &'a str {
    if table.id.is_some() {
        &row.name
    } else {
        &row.id
    }
}

/// Marks one table with how it differs from the same table in another version. The columns only
/// the other version has are added after its own, so that what was removed can be shown.
fn mark_table(table: &mut TableOf, before: &TableOf) {
    let extra: Vec<String> = before
        .columns
        .iter()
        .filter(|column| !table.columns.contains(column))
        .cloned()
        .collect();
    for row in &mut table.rows {
        row.cells.extend(extra.iter().map(|_| String::new()));
    }
    table.columns.extend(extra);
    // A row of the other version, with its cells in this table's columns.
    let cells = |was: &TableRow| -> Vec<String> {
        let cell = |column: &String| {
            let at = before.columns.iter().position(|known| known == column);
            at.and_then(|at| was.cells.get(at))
                .cloned()
                .unwrap_or_default()
        };
        table.columns.iter().map(cell).collect()
    };
    let were: Vec<(&str, Vec<String>, &TableRow)> = before
        .rows
        .iter()
        .map(|was| (row_key(before, was), cells(was), was))
        .collect();
    let keyed_by_name = table.id.is_some();
    let key = |row: &TableRow| {
        if keyed_by_name {
            row.name.clone()
        } else {
            row.id.clone()
        }
    };
    let mut here: HashSet<String> = HashSet::new();
    for row in &mut table.rows {
        here.insert(key(row));
        match were.iter().find(|(known, _, _)| *known == key(row)) {
            None => row.change = Some(Change::Added),
            Some((_, was, before)) if *was != row.cells || before.name != row.name => {
                row.change = Some(Change::Changed);
                row.was = was.clone();
                let renamed = before.name != row.name;
                row.was_name = renamed.then(|| before.name.clone());
            }
            Some(_) => {}
        }
    }
    for (known, was, row) in were {
        if !here.contains(known) {
            table.rows.push(TableRow {
                cells: was,
                change: Some(Change::Removed),
                ..row.clone()
            });
        }
    }
    table.rows.sort_by(|a, b| a.name.cmp(&b.name));
}

/// Marks tables with how they differ from the tables of another version: each row added,
/// changed (with its cells as they were) or removed. `before` is `None` when the other version
/// has no such target, and every row is then added.
pub fn mark_tables(tables: &mut Tables, before: Option<Tables>) {
    let before = before.map(|tables| tables.tables).unwrap_or_default();
    let mut here: HashSet<String> = HashSet::new();
    for table in &mut tables.tables {
        here.insert(table.name.clone());
        match before.iter().find(|was| was.name == table.name) {
            Some(was) => mark_table(table, was),
            None => table
                .rows
                .iter_mut()
                .for_each(|row| row.change = Some(Change::Added)),
        }
    }
    for mut table in before {
        if here.contains(&table.name) {
            continue;
        }
        table
            .rows
            .iter_mut()
            .for_each(|row| row.change = Some(Change::Removed));
        tables.tables.push(table);
    }
    tables.tables.sort_by(|a, b| a.name.cmp(&b.name));
}
