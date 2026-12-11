//! Comparing two versions of the library (DESIGN.md §4.7): common and a variant, or two variants.
//! Each is read by Gulliver as it reads anything, and the two readings are set side by side. A
//! comparison is three things: the list of what was added, removed and changed (here), the
//! picture with the same marked on it ([`mark`], used by `view` when it is given `against`), and
//! what the check finds wrong in one and not in the other (here).

use crate::check::{self, Failure};
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use crate::marks::{Said, Words};
use crate::variant::Variant;
use crate::views::{TableOf, TableRow, Tables, Text, TextPackage, TextThing};
use crate::{Error, views};
use bench_view::{Graph, Link, Mark, Node};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use ts_rs::TS;

/// What `compare` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The version to compare from: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub from: Variant,
    /// The version to compare to: `common`, or a variant's name. What it has that `from` has not
    /// is added.
    pub to: Variant,
    /// One schema or model to compare, with its kind. Without it, everything on the library.
    pub target: Option<Target>,
}

/// What became of a thing from one version to the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Change {
    /// Only the version compared to has it.
    Added,
    /// Only the version compared from has it.
    Removed,
    /// Both have it, and it does not say the same in each.
    Changed,
}

impl From<Change> for Mark {
    fn from(change: Change) -> Mark {
        match change {
            Change::Added => Mark::Added,
            Change::Removed => Mark::Removed,
            Change::Changed => Mark::Changed,
        }
    }
}

/// What it is about a thing that differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum What {
    /// Its name.
    Name,
    /// An element's class.
    Class,
    /// A property: an element's values of it, or what a class's holds.
    Property,
    /// The things it links to by one link.
    Link,
    /// A class's description.
    Description,
    /// The thing itself: one version has it and the other has not.
    Thing,
}

/// One way in which a thing differs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Detail {
    /// What it is that differs.
    pub what: What,
    /// The property's or the link's name. For a name, a class or a description, that word.
    pub name: String,
    /// What the version compared from says. Empty where it says nothing.
    pub before: Vec<String>,
    /// What the version compared to says. Empty where it says nothing.
    pub after: Vec<String>,
}

/// One class or element that differs.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ThingCompared {
    /// Its id in full.
    pub id: String,
    /// Its name, as the later version that has it says it.
    pub name: String,
    /// An element's class.
    pub class: Option<String>,
    /// What became of it.
    pub change: Change,
    /// For a thing that changed, each way in which it differs. A thing added or removed is itself
    /// the difference and lists none.
    pub details: Vec<Detail>,
}

/// One schema or model in which something differs.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TargetCompared {
    /// The schema or model, as a command takes it.
    pub target: String,
    /// Whether it is a schema or a model.
    pub kind: Kind,
    /// Its id.
    pub id: String,
    /// The things that differ: added, then changed, then removed, each in name order.
    pub things: Vec<ThingCompared>,
}

/// What Gulliver's check finds wrong in one version and not in the other.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Checks {
    /// What is wrong only in the version compared from: the other put it right.
    pub only_from: Vec<Failure>,
    /// What is wrong only in the version compared to: it broke this.
    pub only_to: Vec<Failure>,
    /// How many things are wrong in both alike.
    pub both: usize,
}

/// What `compare` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Compared {
    /// The version compared from.
    pub from: String,
    /// The version compared to.
    pub to: String,
    /// Every schema and model in which something differs. Empty when the two say the same.
    pub targets: Vec<TargetCompared>,
    /// What the check finds wrong in one and not in the other.
    pub checks: Checks,
}

/// One version of the library, read: what every thing says, and what the check finds wrong.
pub struct Side {
    said: Vec<(Target, Said)>,
    failures: Vec<Failure>,
}

impl Side {
    /// Reads one version: every schema and model on the library, or only `target`.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when Gulliver cannot list the library.
    pub fn read(kernel: &mut Kernel, target: Option<&Target>) -> Result<Side, Error> {
        let listed = kernel.listing()?.entries.into_iter();
        let targets: Vec<Target> = listed
            .map(|listed| listed.target)
            .filter(|listed| target.is_none_or(|only| only == listed))
            .collect();
        let failures = check::check(kernel, &targets)?;
        // A schema or model that cannot be read says nothing here; the check says why.
        let read = |target: Target| {
            let said = Said::of(kernel, &target).unwrap_or_default();
            (target, said)
        };
        Ok(Side {
            said: targets.into_iter().map(read).collect(),
            failures,
        })
    }

    /// Returns what the things of one schema or model say in this version.
    fn of(&self, target: &Target) -> Option<&Said> {
        let found = self.said.iter().find(|(known, _)| known == target);
        found.map(|(_, said)| said)
    }
}

/// Sets two versions side by side.
pub fn between(ask: &Ask, from: &Side, to: &Side) -> Compared {
    let nothing = Said::default();
    let mut targets: Vec<&Target> = to.said.iter().map(|(target, _)| target).collect();
    let only_before = from.said.iter().map(|(target, _)| target);
    targets.extend(only_before.filter(|target| to.of(target).is_none()));
    let compared = |target: &Target| TargetCompared {
        target: target.to_string(),
        kind: target.kind,
        id: target.id.clone(),
        things: things(
            from.of(target).unwrap_or(&nothing),
            to.of(target).unwrap_or(&nothing),
        ),
    };
    let differing = targets.into_iter().map(compared);
    let missing_from = |these: &[Failure], those: &[Failure]| -> Vec<Failure> {
        let only = these.iter().filter(|failure| !those.contains(failure));
        only.cloned().collect()
    };
    let only_to = missing_from(&to.failures, &from.failures);
    Compared {
        from: ask.from.to_string(),
        to: ask.to.to_string(),
        targets: differing
            .filter(|target| !target.things.is_empty())
            .collect(),
        checks: Checks {
            both: to.failures.len() - only_to.len(),
            only_from: missing_from(&from.failures, &to.failures),
            only_to,
        },
    }
}

/// Lists the things that differ between two readings of one schema or model: added, then changed,
/// then removed, each in name order.
pub fn things(before: &Said, after: &Said) -> Vec<ThingCompared> {
    let thing = |id: &String, words: &Words, change: Change, details: Vec<Detail>| ThingCompared {
        id: id.clone(),
        name: words.name.clone(),
        class: words.class.clone(),
        change,
        details,
    };
    let mut found: Vec<ThingCompared> = Vec::new();
    for (id, now) in &after.0 {
        match before.0.get(id) {
            None => found.push(thing(id, now, Change::Added, Vec::new())),
            Some(was) if was != now => {
                found.push(thing(id, now, Change::Changed, details(was, now)))
            }
            Some(_) => {}
        }
    }
    let gone = before.0.iter().filter(|(id, _)| !after.0.contains_key(*id));
    found.extend(gone.map(|(id, was)| thing(id, was, Change::Removed, Vec::new())));
    let order = |change: Change| match change {
        Change::Added => 0,
        Change::Changed => 1,
        Change::Removed => 2,
    };
    found.sort_by(|a, b| (order(a.change), &a.name).cmp(&(order(b.change), &b.name)));
    found
}

/// Gathers pairs of a name and a value into the values of each name.
fn by_name<'a>(pairs: impl Iterator<Item = (&'a str, String)>) -> BTreeMap<&'a str, Vec<String>> {
    let mut gathered: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (name, value) in pairs {
        gathered.entry(name).or_default().push(value);
    }
    gathered
}

/// Lists each name whose values are not the same before and after.
fn differing(
    what: What,
    before: &BTreeMap<&str, Vec<String>>,
    after: &BTreeMap<&str, Vec<String>>,
) -> Vec<Detail> {
    let names: BTreeSet<&str> = before.keys().chain(after.keys()).copied().collect();
    let values = |of: &BTreeMap<&str, Vec<String>>, name: &str| -> Vec<String> {
        of.get(name).cloned().unwrap_or_default()
    };
    let detail = |name: &str| Detail {
        what,
        name: name.to_string(),
        before: values(before, name),
        after: values(after, name),
    };
    let details = names.into_iter().map(detail);
    details
        .filter(|detail| detail.before != detail.after)
        .collect()
}

/// Lists each way in which one thing differs between two readings of it.
pub fn details(before: &Words, after: &Words) -> Vec<Detail> {
    let one = |what: What, name: &str, was: Vec<String>, now: Vec<String>| Detail {
        what,
        name: name.to_string(),
        before: was,
        after: now,
    };
    let said = |words: &Words| -> Vec<String> { words.class.iter().cloned().collect() };
    let about = |words: &Words| -> Vec<String> { words.about.iter().cloned().collect() };
    let mut found = Vec::new();
    if before.name != after.name {
        let (was, now) = (vec![before.name.clone()], vec![after.name.clone()]);
        found.push(one(What::Name, "name", was, now));
    }
    if before.class != after.class {
        found.push(one(What::Class, "class", said(before), said(after)));
    }
    found.extend(differing(
        What::Property,
        &properties(before),
        &properties(after),
    ));
    found.extend(differing(What::Link, &linked(before), &linked(after)));
    if before.about != after.about {
        found.push(one(
            What::Description,
            "description",
            about(before),
            about(after),
        ));
    }
    found
}

/// Gathers what one thing says, by the property's name.
fn properties(words: &Words) -> BTreeMap<&str, Vec<String>> {
    by_name(
        words
            .says
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone())),
    )
}

/// Gathers the things one thing links to, by the link's name, each by the last part of its id.
fn linked(words: &Words) -> BTreeMap<&str, Vec<String>> {
    let named = words
        .links
        .iter()
        .map(|(name, to)| (name.as_deref().unwrap_or("extends"), short(to).to_string()));
    by_name(named)
}

/// The version a picture is compared against: the same view of it, and what became of each
/// thing between it and the version on screen.
#[derive(Debug, Default)]
pub struct Before {
    /// The view as the other version resolves it. Empty when it has no such target, or nothing
    /// for the view to start from.
    pub graph: Graph,
    /// Which package each of its things is in.
    pub package: HashMap<String, String>,
    /// What became of each thing that differs, by its id.
    pub changes: HashMap<String, Change>,
}

impl Before {
    /// Reads the version a picture is compared against, and sets what its things say beside
    /// what `after` says: the same target as the version on screen reads it.
    pub fn read(scene: views::Scene, after: &Said) -> Before {
        let target = scene.ask.target.clone();
        let said = Said::of(scene.kernel, &target).unwrap_or_default();
        let compared = things(&said, after).into_iter();
        let (graph, package) = views::resolved(scene).unwrap_or_default();
        Before {
            graph,
            package,
            changes: compared.map(|thing| (thing.id, thing.change)).collect(),
        }
    }
}

/// How a link is known from one version to the other: its two ends and its name.
type LinkName<'a> = (&'a str, &'a str, Option<&'a str>);

fn link_name(link: &Link) -> LinkName<'_> {
    (&link.from, &link.to, link.label.as_deref())
}

/// Puts a removed thing into the boxes of a picture, inside the box that held it if that is
/// still drawn. Gives the thing back when its holder is not among them.
fn put_inside(nodes: &mut Vec<Node>, holder: &str, mut thing: Node) -> Option<Node> {
    for node in nodes {
        if node.id == holder {
            node.children.push(thing);
            return None;
        }
        thing = put_inside(&mut node.children, holder, thing)?;
    }
    Some(thing)
}

/// Marks a picture with a comparison: each thing that was added or changed, each link that was
/// added, and, drawn in from the version compared against, the things and links that were
/// removed.
pub fn mark(graph: &mut Graph, before: &Before) {
    fn mark_each(nodes: &mut [Node], changes: &HashMap<String, Change>) {
        for node in nodes {
            node.mark = changes.get(&node.id).map(|change| Mark::from(*change));
            mark_each(&mut node.children, changes);
        }
    }
    mark_each(&mut graph.nodes, &before.changes);

    let mut drawn: HashSet<String> = HashSet::new();
    graph.walk(&mut |node| {
        drawn.insert(node.id.clone());
    });
    fn removed<'a>(
        nodes: &'a [Node],
        holder: Option<&'a str>,
        found: &mut Vec<(Option<&'a str>, &'a Node)>,
    ) {
        for node in nodes {
            found.push((holder, node));
            removed(&node.children, Some(&node.id), found);
        }
    }
    let mut were = Vec::new();
    removed(&before.graph.nodes, None, &mut were);
    for (holder, node) in were {
        let gone = before.changes.get(&node.id) == Some(&Change::Removed);
        if !gone || !drawn.insert(node.id.clone()) {
            continue;
        }
        let thing = Node {
            children: Vec::new(),
            mark: Some(Mark::Removed),
            ..node.clone()
        };
        let outside = match holder {
            Some(holder) => put_inside(&mut graph.nodes, holder, thing),
            None => Some(thing),
        };
        graph.nodes.extend(outside);
    }

    let were: HashSet<LinkName> = before.graph.links.iter().map(link_name).collect();
    let mut are: HashSet<(String, String, Option<String>)> = HashSet::new();
    for link in &mut graph.links {
        if !were.contains(&link_name(link)) {
            link.mark = Some(Mark::Added);
        }
        are.insert((link.from.clone(), link.to.clone(), link.label.clone()));
    }
    let gone = |link: &&Link| {
        let name = (link.from.clone(), link.to.clone(), link.label.clone());
        !are.contains(&name) && drawn.contains(&link.from) && drawn.contains(&link.to)
    };
    let taken_away = before.graph.links.iter().filter(gone).map(|link| Link {
        mark: Some(Mark::Removed),
        ..link.clone()
    });
    graph.links.extend(taken_away.collect::<Vec<Link>>());
}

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
