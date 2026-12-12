//! One schema or model as two versions read it, set side by side. This is the one place that
//! works out what became of a thing. The list `compare` answers, the signs in the library, and
//! the marks on a picture, in the text and in the tables are all read from a [`Comparison`], so
//! they cannot disagree.

use super::said::{Said, Words};
use crate::kernel::short;
use bench_view::Change;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use ts_rs::TS;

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

/// What became of each thing of one schema or model, from one version to another.
#[derive(Debug, Clone, Default)]
pub struct Comparison {
    /// The things that differ: added, then changed, then removed, each in name order.
    things: Vec<ThingCompared>,
    /// Where each of them is in `things`, by its id.
    at: HashMap<String, usize>,
}

impl Comparison {
    /// Sets two readings of one schema or model side by side: `before` is the version compared
    /// from, `after` the version compared to. What only `after` has is added.
    pub fn between(before: &Said, after: &Said) -> Comparison {
        Comparison::listing(differing_things(before, after))
    }

    /// Makes a comparison of the things that differ, in the order they are to be listed.
    fn listing(things: Vec<ThingCompared>) -> Comparison {
        let place = |(at, thing): (usize, &ThingCompared)| (thing.id.clone(), at);
        Comparison {
            at: things.iter().enumerate().map(place).collect(),
            things,
        }
    }

    /// Leaves only the things that `keep` answers for, by their ids: what a view of a selection
    /// compares.
    pub fn only(self, keep: impl Fn(&str) -> bool) -> Comparison {
        let things = self.things.into_iter();
        Comparison::listing(things.filter(|thing| keep(&thing.id)).collect())
    }

    /// Returns the things that differ: added, then changed, then removed, each in name order.
    pub fn things(&self) -> &[ThingCompared] {
        &self.things
    }

    /// Returns one thing that differs, by its id. `None` for a thing that is the same in both.
    pub fn of(&self, id: &str) -> Option<&ThingCompared> {
        self.at.get(id).map(|at| &self.things[*at])
    }

    /// Returns what became of a thing, by its id. `None` for a thing that is the same in both.
    pub fn change(&self, id: &str) -> Option<Change> {
        self.of(id).map(|thing| thing.change)
    }
}

/// Lists the things that differ between two readings of one schema or model: added, then changed,
/// then removed, each in name order.
fn differing_things(before: &Said, after: &Said) -> Vec<ThingCompared> {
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
fn details(before: &Words, after: &Words) -> Vec<Detail> {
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
