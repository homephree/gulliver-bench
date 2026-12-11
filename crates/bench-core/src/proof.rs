//! The proof that two readings of the library say the same thing (DESIGN.md §4.6, §4.8).
//!
//! Compacting and adopting replace files with other files that are meant to say the same. Before
//! anything is replaced, Gulliver reads the library both ways and every statement of every schema
//! and model is set side by side. If one reading says anything the other does not, nothing is
//! written, and what differs is shown.
//!
//! A statement is a subject, a property and a value: a triple of the graph Gulliver resolves. It
//! is read here with nothing left out and nothing interpreted, so the proof does not depend on
//! what the bench knows how to draw or to write.

use crate::Error;
use crate::kernel::Kernel;
use crate::library::Target;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use ts_rs::TS;

/// The property that says what class a thing is of.
pub(crate) const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

/// Every statement of a schema or a model, with what kind of thing each end is.
const STATEMENTS: &str = "SELECT ?s ?p ?o (isBlank(?s) AS ?unnamed) (isIRI(?o) AS ?thing) \
    (isBlank(?o) AS ?nameless) (DATATYPE(?o) AS ?datatype) (LANG(?o) AS ?language) \
    WHERE { ?s ?p ?o }";

/// How deep a thing with no name is described by what it says, before the description stops. The
/// shapes Gulliver writes are a few levels deep; this is only a guard against a ring of them.
const DEPTH: usize = 12;

/// One end of a statement.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Term {
    /// A thing with an id: the id in full.
    Thing(String),
    /// A thing with no id of its own, by the label this reading gave it. The label means nothing
    /// outside the reading.
    Nameless(String),
    /// A value: its text, with its datatype and its language where it has them.
    Value {
        /// The value, as written.
        text: String,
        /// What kind of value it is, and in what language: part of what is said.
        kind: String,
    },
}

/// One statement of a schema or a model, as Gulliver holds it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Statement {
    /// What it is about.
    pub(crate) subject: Term,
    /// The property, by its id in full.
    pub(crate) property: String,
    /// What it says of it.
    pub(crate) value: Term,
}

/// Reads every statement of a schema or a model.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when
/// Gulliver cannot read it.
pub(crate) fn statements(kernel: &mut Kernel, target: &Target) -> Result<Vec<Statement>, Error> {
    let rows = kernel.select(target, STATEMENTS)?.rows;
    Ok(rows.into_iter().map(statement).collect())
}

/// Reads one row of [`STATEMENTS`].
fn statement(row: Vec<Option<String>>) -> Statement {
    let mut cells = row.into_iter().map(Option::unwrap_or_default);
    let mut next = || cells.next().unwrap_or_default();
    let (subject, property, value) = (next(), next(), next());
    let (unnamed, thing, nameless) = (next() == "true", next() == "true", next() == "true");
    let (datatype, language) = (next(), next());
    let subject = if unnamed {
        Term::Nameless(subject)
    } else {
        Term::Thing(subject)
    };
    let value = match (thing, nameless) {
        (true, _) => Term::Thing(value),
        (_, true) => Term::Nameless(value),
        _ => Term::Value {
            text: value,
            kind: format!("{datatype} {language}").trim().to_string(),
        },
    };
    Statement {
        subject,
        property,
        value,
    }
}

/// One statement in words that are the same in every reading: a thing with no name is written as
/// everything it says.
type Said = (String, String, String);

/// Writes statements so that two readings can be set side by side: each thing with no name is
/// replaced by what it says, which does not change from one reading to the next as its label
/// does.
///
/// A statement made twice is one statement. Gulliver writes some of what it holds once for each
/// file it reads (the shapes it checks a model by have no names), so two readings of the same
/// thing from different numbers of files hold different numbers of the same statements.
fn in_words(statements: &[Statement]) -> BTreeSet<Said> {
    let mut of: HashMap<&str, Vec<&Statement>> = HashMap::new();
    for statement in statements {
        if let Term::Nameless(label) = &statement.subject {
            of.entry(label).or_default().push(statement);
        }
    }
    let said = |statement: &Statement| {
        (
            word(&statement.subject, &of, DEPTH),
            statement.property.clone(),
            word(&statement.value, &of, DEPTH),
        )
    };
    statements.iter().map(said).collect()
}

/// Writes one end of a statement. A thing with no name is written as what it says, as deep as
/// `depth` allows.
fn word(term: &Term, of: &HashMap<&str, Vec<&Statement>>, depth: usize) -> String {
    match term {
        Term::Thing(id) => id.clone(),
        Term::Value { text, kind } if kind.is_empty() => format!("\"{text}\""),
        Term::Value { text, kind } => format!("\"{text}\" ({kind})"),
        Term::Nameless(_) if depth == 0 => "[…]".to_string(),
        Term::Nameless(label) => {
            let says = of
                .get(label.as_str())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let line = |statement: &&Statement| {
                let value = word(&statement.value, of, depth - 1);
                format!("{} {value}", statement.property)
            };
            let lines: BTreeSet<String> = says.iter().map(line).collect();
            format!("[{}]", lines.into_iter().collect::<Vec<_>>().join("; "))
        }
    }
}

/// Which of two readings says something the other does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Only {
    /// The library as it stands: the files that were to be replaced.
    Before,
    /// The library as it would be: the files that were to replace them.
    After,
}

/// One statement that only one of two readings makes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Difference {
    /// The schema or model it is a statement of, as a command takes it.
    pub target: String,
    /// The reading that says it. The other does not.
    pub only: Only,
    /// What it is about: a thing's id in full. A thing with no id is written as what it says.
    pub subject: String,
    /// The property, by its id in full.
    pub property: String,
    /// What it says of it.
    pub value: String,
}

/// Every statement of every schema and model on a library, in one reading.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Graphs(BTreeMap<String, BTreeSet<Said>>);

impl Graphs {
    /// Reads every schema and model the library lists.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when Gulliver cannot read the library or one of its targets.
    pub(crate) fn of(kernel: &mut Kernel) -> Result<Graphs, Error> {
        let mut graphs = BTreeMap::new();
        for listed in kernel.listing()?.entries {
            let said = in_words(&statements(kernel, &listed.target)?);
            graphs.insert(listed.target.to_string(), said);
        }
        Ok(Graphs(graphs))
    }

    /// Lists every statement that this reading makes and `after` does not, and the other way
    /// about. Nothing listed is the proof that the two say the same.
    pub(crate) fn differences(&self, after: &Graphs) -> Vec<Difference> {
        let targets: BTreeSet<&String> = self.0.keys().chain(after.0.keys()).collect();
        let mut found = Vec::new();
        for target in targets {
            let nothing = BTreeSet::new();
            let was = self.0.get(target).unwrap_or(&nothing);
            let now = after.0.get(target).unwrap_or(&nothing);
            let only = |only: Only, said: &Said| Difference {
                target: target.clone(),
                only,
                subject: said.0.clone(),
                property: said.1.clone(),
                value: said.2.clone(),
            };
            found.extend(was.difference(now).map(|said| only(Only::Before, said)));
            found.extend(now.difference(was).map(|said| only(Only::After, said)));
        }
        found
    }
}
