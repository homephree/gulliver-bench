//! The matrix: which of these link to which of those, as a grid of words and not a picture.

use super::{Marking, Show, Versions, View, whole};
use crate::Error;
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use bench_view::{Change, LinkKind};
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
    pub cells: Vec<Vec<Cell>>,
    /// What a cell says, as a sentence.
    pub what: &'static str,
    /// Which version this is of, and what it is set beside.
    pub versions: Versions,
}

/// One cell of a grid.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Cell {
    /// What the cell says. Empty where there is nothing to say.
    pub says: String,
    /// What became of what it says, from the version the grid is set beside. A cell stands for
    /// no one thing, so this is found by setting the two grids side by side: `added` where only
    /// this version says anything, `removed` where only the other does, `changed` where they
    /// say different things.
    pub change: Option<Change>,
    /// What it said in the version the grid is set beside, for a cell that changed or was
    /// removed, when the comparison is shown in full.
    pub was: Option<String>,
}

/// Where a cell is in a grid: the name of its row, and of its column.
type Place = (String, String);

/// What the cells of a grid say, by where each is. Only cells that say something are here.
type Said = BTreeMap<Place, String>;

/// Returns the row a place is in.
fn row(place: &Place) -> &String {
    &place.0
}

/// Returns the column a place is in.
fn column(place: &Place) -> &String {
    &place.1
}

impl Cell {
    /// Makes a cell from what it says now and what it said in the version set beside, showing
    /// as much of the difference as `marking` says.
    fn compared(now: Option<&String>, was: Option<&String>, marking: Marking) -> Cell {
        let change = match (was, now) {
            (None, Some(_)) => Some(Change::Added),
            (Some(_), None) => Some(Change::Removed),
            (Some(was), Some(now)) if was != now => Some(Change::Changed),
            _ => None,
        };
        let in_full = marking == Marking::Full;
        Cell {
            says: now.cloned().unwrap_or_default(),
            // Signs say what was added or changed, and nothing of what is gone.
            change: change.filter(|change| in_full || *change != Change::Removed),
            was: was.filter(|_| in_full && change.is_some()).cloned(),
        }
    }
}

impl Grid {
    /// Returns what the cells say, by row and column.
    fn said(&self) -> Said {
        let mut said = Said::new();
        for (row, cells) in self.rows.iter().zip(&self.cells) {
            for (column, cell) in self.columns.iter().zip(cells) {
                if !cell.says.is_empty() {
                    said.insert((row.clone(), column.clone()), cell.says.clone());
                }
            }
        }
        said
    }

    /// Lays cells out as a grid with a row for each of `rows` and a column for each of
    /// `columns`.
    fn laid_out(
        &mut self,
        rows: BTreeSet<String>,
        columns: BTreeSet<String>,
        cell: impl Fn(&Place) -> Cell,
    ) {
        let row_of = |row: &String| {
            columns
                .iter()
                .map(|column| cell(&(row.clone(), column.clone())))
                .collect()
        };
        self.cells = rows.iter().map(row_of).collect();
        self.rows = rows.into_iter().collect();
        self.columns = columns.into_iter().collect();
    }

    /// Sets the grid beside the same grid of another version: `before`, which is `None` when
    /// that version has no such target. Each cell then says what became of it. In full, the
    /// rows and columns only the other version has are listed in, and a cell says what it was;
    /// by signs, the grid keeps its own rows and columns.
    pub fn set_beside(&mut self, before: Option<&Grid>, marking: Marking) {
        let (now, was) = (self.said(), before.map(Grid::said).unwrap_or_default());
        let listed = |place: fn(&Place) -> &String| {
            let gone = was.keys().filter(|_| marking == Marking::Full);
            now.keys().chain(gone).map(place).cloned().collect()
        };
        let (rows, columns) = (listed(row), listed(column));
        self.laid_out(rows, columns, |at| {
            Cell::compared(now.get(at), was.get(at), marking)
        });
    }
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
    let said = links(kernel, target)?;
    let place = |place: fn(&Place) -> &String| said.keys().map(place).cloned().collect();
    let what = if of_schema {
        "the properties by which the class on the left refers to the class above"
    } else {
        "the links from elements of the class on the left to elements of the class above, by name, \
         with how many"
    };
    let mut grid = Grid {
        target: target.to_string(),
        view: VIEW.name,
        title: format!("{} of {}", VIEW.title, target.id),
        rows: Vec::new(),
        columns: Vec::new(),
        cells: Vec::new(),
        what,
        versions: Versions::default(),
    };
    let plain = |at: &Place| Cell {
        says: said.get(at).cloned().unwrap_or_default(),
        ..Cell::default()
    };
    grid.laid_out(place(row), place(column), plain);
    Ok(grid)
}

/// Reads what each cell of a target's matrix says: the names of the links from the things of
/// one row to the things of one column. A schema's rows and columns are its classes, and a
/// model's the classes of its elements, where each name is said with how many links there are.
fn links(kernel: &mut Kernel, target: &Target) -> Result<Said, Error> {
    let of_schema = target.kind == Kind::Schema;
    let graph = whole(kernel, target, "name")?.graph;
    // A class stands for itself, and an element for its class.
    let stands_for = |node: &bench_view::Node| {
        if of_schema {
            node.label.clone()
        } else {
            node.kind.clone().unwrap_or_default()
        }
    };
    let of: HashMap<&str, String> = graph
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), stands_for(node)))
        .collect();
    let mut counted: BTreeMap<Place, BTreeMap<String, usize>> = BTreeMap::new();
    for link in graph
        .links
        .iter()
        .filter(|link| link.kind != LinkKind::Extends)
    {
        if let (Some(from), Some(to)) = (of.get(link.from.as_str()), of.get(link.to.as_str())) {
            let names = counted.entry((from.clone(), to.clone())).or_default();
            *names
                .entry(link.label.clone().unwrap_or_default())
                .or_default() += 1;
        }
    }
    let name = |(name, count): (&String, &usize)| {
        if of_schema {
            name.clone()
        } else {
            format!("{name} {count}")
        }
    };
    let says =
        |names: &BTreeMap<String, usize>| names.iter().map(name).collect::<Vec<_>>().join(", ");
    Ok(counted
        .iter()
        .map(|(at, names)| (at.clone(), says(names)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a grid of the cells that say something, each by its row and its column.
    fn grid(said: &[(&str, &str, &str)]) -> Grid {
        let place = |(row, column, says): &(&str, &str, &str)| {
            ((row.to_string(), column.to_string()), says.to_string())
        };
        let said: Said = said.iter().map(place).collect();
        let names = |name: fn(&Place) -> &String| said.keys().map(name).cloned().collect();
        let mut grid = Grid {
            target: String::new(),
            view: VIEW.name,
            title: String::new(),
            rows: Vec::new(),
            columns: Vec::new(),
            cells: Vec::new(),
            what: "",
            versions: Versions::default(),
        };
        let plain = |at: &Place| Cell {
            says: said.get(at).cloned().unwrap_or_default(),
            ..Cell::default()
        };
        grid.laid_out(names(row), names(column), plain);
        grid
    }

    /// Returns what a cell says became of it, and what it was.
    fn cell<'a>(grid: &'a Grid, row: &str, column: &str) -> (Option<Change>, Option<&'a str>) {
        let row = grid.rows.iter().position(|name| name == row).unwrap();
        let column = grid.columns.iter().position(|name| name == column).unwrap();
        let cell = &grid.cells[row][column];
        (cell.change, cell.was.as_deref())
    }

    #[test]
    fn signs_mark_what_was_added_and_changed_and_keep_the_grid_as_it_is() {
        let before = grid(&[("A", "B", "x 1"), ("C", "B", "y 1")]);
        let mut after = grid(&[("A", "B", "x 2"), ("A", "D", "z 1")]);
        after.set_beside(Some(&before), Marking::Signs);
        assert_eq!(after.rows, ["A"]);
        assert_eq!(after.columns, ["B", "D"]);
        assert_eq!(cell(&after, "A", "B"), (Some(Change::Changed), None));
        assert_eq!(cell(&after, "A", "D"), (Some(Change::Added), None));
    }

    #[test]
    fn in_full_what_is_gone_is_listed_in_and_a_cell_says_what_it_was() {
        let before = grid(&[("A", "B", "x 1"), ("C", "B", "y 1")]);
        let mut after = grid(&[("A", "B", "x 2"), ("A", "D", "z 1")]);
        after.set_beside(Some(&before), Marking::Full);
        assert_eq!(after.rows, ["A", "C"]);
        assert_eq!(after.columns, ["B", "D"]);
        assert_eq!(cell(&after, "A", "B"), (Some(Change::Changed), Some("x 1")));
        assert_eq!(cell(&after, "A", "D"), (Some(Change::Added), None));
        assert_eq!(cell(&after, "C", "B"), (Some(Change::Removed), Some("y 1")));
        assert_eq!(cell(&after, "C", "D"), (None, None));
    }

    #[test]
    fn beside_a_version_with_no_such_target_every_cell_is_added() {
        let mut after = grid(&[("A", "B", "x 1")]);
        after.set_beside(None, Marking::Full);
        assert_eq!(cell(&after, "A", "B"), (Some(Change::Added), None));
    }
}
