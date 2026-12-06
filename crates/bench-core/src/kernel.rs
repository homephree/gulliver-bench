//! Gulliver, linked in. This is the only module that touches the kernel; everything it returns is
//! plain data.
//!
//! A `Kernel` is one loaded library: Gulliver's standing workspace, opened in the directory of the
//! library file and never in the process's working directory, so several can be open at once and
//! none depends on where the program was started. `flags` are extra library entries; none means the
//! library file's own. That is how a variant will be read (DESIGN.md §4.1): a variant is a
//! different library.

use gulliver::diagnostic::DiagnosticDocument;
use gulliver::model::files::Kind;
use gulliver::model::library::{LibraryRequest, list};
use gulliver::model::standing::Standing;
use gulliver::model::view::RawSelection;
use gulliver::model::workspace::{Cell, QueryOutcome, QueryRequest};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn problem(document: DiagnosticDocument) -> String {
    document
        .diagnostics
        .iter()
        .map(|d| d.message.trim_end().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The last part of an IRI: after `#`, else after the last `/`.
pub fn short(iri: &str) -> &str {
    iri.rsplit_once('#')
        .map(|(_, name)| name)
        .or_else(|| iri.rsplit_once('/').map(|(_, name)| name))
        .unwrap_or(iri)
}

/// A SELECT's answer: each cell as text, IRIs in full; an unbound cell is `None`.
pub struct Table {
    pub rows: Vec<Vec<Option<String>>>,
}

/// A schema or a model as Gulliver draws it: the things, and the links between them. A schema's
/// things are its classes, and a class's `kind` is its package (`Class` when it has none); a
/// model's are its elements, each with its class as `kind` and its literal properties as `details`.
pub struct Seen {
    pub things: Vec<SeenThing>,
    pub links: Vec<SeenLink>,
}

pub struct SeenThing {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub details: BTreeMap<String, Vec<String>>,
}

pub struct SeenLink {
    pub from: String,
    pub to: String,
    /// The link's name in full: a property or a relationship type, or `extends` between classes.
    pub name: String,
}

pub struct Kernel {
    directory: PathBuf,
    flags: Vec<String>,
    standing: Standing,
}

impl Kernel {
    /// Loads the library found from `directory` (its `gulliver.yaml`), or the entries `flags` name
    /// in its place.
    pub fn open(directory: &Path, flags: &[String]) -> Result<Kernel, String> {
        let standing = Standing::open_in(directory, flags).map_err(problem)?;
        Ok(Kernel {
            directory: directory.to_path_buf(),
            flags: flags.to_vec(),
            standing,
        })
    }

    /// Looks at the files again and rebuilds if any changed. The answer counts the rebuilds, so it
    /// changes when the library does.
    pub fn refresh(&mut self) -> Result<u64, String> {
        self.standing.refresh().map_err(problem)?;
        Ok(self.standing.generation())
    }

    /// What is on the library: Gulliver's own listing (entries, every id with its kind, schemas and
    /// files, and the files that could not be read), as data.
    pub fn listing(&self) -> Result<Value, String> {
        let listing = list(
            &LibraryRequest {
                flags: self.flags.clone(),
                root_file: None,
                also: Vec::new(),
            },
            &self.directory,
        )
        .map_err(problem)?;
        serde_json::to_value(&listing).map_err(|e| e.to_string())
    }

    /// Runs a SELECT over a schema or a model, by id.
    pub fn select(&mut self, schema: bool, id: &str, sparql: &str) -> Result<Table, String> {
        let kind = if schema { Kind::Schema } else { Kind::Model };
        let workspace = self.standing.workspace().map_err(problem)?;
        let answer = workspace.query_id(
            kind,
            id,
            &[],
            &QueryRequest {
                sparql: sparql.to_string(),
                own: false,
                edges: false,
            },
        );
        // Gulliver keeps warnings for its command line to print; a linked program has to take them
        // or they pile up.
        let _ = gulliver::diagnostic::take_warnings();
        match answer.map_err(problem)?.outcome {
            QueryOutcome::Rows { rows, .. } => Ok(Table {
                rows: rows
                    .into_iter()
                    .map(|row| {
                        row.into_iter()
                            .map(|cell| cell.as_ref().map(Cell::text))
                            .collect()
                    })
                    .collect(),
            }),
            QueryOutcome::Boolean(_) => Err("the query is an ASK; a SELECT is needed here".into()),
        }
    }

    /// A schema or a model, by id, as Gulliver's own `view` gives it: everything it holds and what
    /// it imports, less what it retracts.
    pub fn view(&mut self, schema: bool, id: &str) -> Result<Seen, String> {
        let workspace = self.standing.workspace().map_err(problem)?;
        let drawn = if schema {
            workspace.view_schema_id(id, false, RawSelection::default(), None)
        } else {
            workspace.view_model_id(
                id,
                &[],
                false,
                RawSelection {
                    all_properties: true,
                    ..Default::default()
                },
                None,
            )
        };
        let _ = gulliver::diagnostic::take_warnings();
        let drawn = drawn.map_err(problem)?;
        Ok(Seen {
            things: drawn
                .nodes
                .into_iter()
                .map(|node| SeenThing {
                    id: node.id,
                    kind: node.type_iri,
                    label: node.label,
                    details: node.details,
                })
                .collect(),
            links: drawn
                .edges
                .into_iter()
                .map(|edge| SeenLink {
                    from: edge.source,
                    to: edge.target,
                    name: edge.type_iri,
                })
                .collect(),
        })
    }

    /// The files that make up a schema or a model, in the order Gulliver numbers them: a query's
    /// `GRAPH ?g` names a part as `gulliver:model/<id>/<number>`, and the number is a place in this
    /// list.
    pub fn parts(&mut self, schema: bool, id: &str) -> Result<Vec<PathBuf>, String> {
        let kind = if schema { Kind::Schema } else { Kind::Model };
        Ok(self
            .standing
            .workspace()
            .map_err(problem)?
            .part_paths(kind, id))
    }
}
