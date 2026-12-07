//! Gulliver, linked in. This is the only module that touches the kernel; everything it returns is
//! plain data.
//!
//! A `Kernel` is one loaded library: Gulliver's standing workspace, opened in the directory of the
//! library file and never in the process's working directory, so several can be open at once and
//! none depends on where the program was started. `flags` are extra library entries; none means the
//! library file's own. That is how a variant will be read (DESIGN.md §4.1): a variant is a
//! different library.

use crate::Error;
use crate::library::Kind;
use gulliver::diagnostic::DiagnosticDocument;
use gulliver::model::files;
use gulliver::model::library::{LibraryRequest, list};
use gulliver::model::standing::Standing;
use gulliver::model::view::RawSelection;
use gulliver::model::workspace::{Cell, QueryOutcome, QueryRequest, Workspace};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What Gulliver found wrong, as the bench's error: the project's files are what it reads.
fn problem(document: DiagnosticDocument) -> Error {
    let messages: Vec<&str> = document
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.trim_end())
        .collect();
    Error::Project(messages.join("\n"))
}

/// Returns Gulliver's own kind for a schema or a model.
fn gulliver_kind(schema: bool) -> files::Kind {
    if schema {
        files::Kind::Schema
    } else {
        files::Kind::Model
    }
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

/// What is on the library, as Gulliver lists it.
pub struct Listing {
    /// Every schema and model, in Gulliver's order.
    pub entries: Vec<Listed>,
    /// One line for each file the library selects that could not be read.
    pub skipped: Vec<String>,
}

/// One schema or model on the library.
pub struct Listed {
    pub kind: Kind,
    pub id: String,
    /// The ids of the schemas a model is written against. A schema has none.
    pub schemas: Vec<String>,
    /// The files that make it up, in the order Gulliver reads them.
    pub files: Vec<PathBuf>,
}

pub struct Kernel {
    directory: PathBuf,
    flags: Vec<String>,
    standing: Standing,
}

impl Kernel {
    /// Loads the library found from `directory` (its `gulliver.yaml`), or the entries `flags` name
    /// in its place.
    pub fn open(directory: &Path, flags: &[String]) -> Result<Kernel, Error> {
        let standing = Standing::open_in(directory, flags).map_err(problem)?;
        Ok(Kernel {
            directory: directory.to_path_buf(),
            flags: flags.to_vec(),
            standing,
        })
    }

    /// Looks at the files again and rebuilds if any changed. The answer counts the rebuilds, so it
    /// changes when the library does.
    pub fn refresh(&mut self) -> Result<u64, Error> {
        self.standing.refresh().map_err(problem)?;
        Ok(self.standing.generation())
    }

    /// Lists what is on the library: every schema and model with its files, and the files that
    /// could not be read. Gulliver lists viewpoints too; the bench has no use for them.
    pub fn listing(&self) -> Result<Listing, Error> {
        let request = LibraryRequest {
            flags: self.flags.clone(),
            root_file: None,
            also: Vec::new(),
        };
        let listing = list(&request, &self.directory).map_err(problem)?;
        let entries = listing
            .ids
            .into_iter()
            .filter_map(|listed| {
                let kind = match listed.kind {
                    "schema" => Kind::Schema,
                    "model" => Kind::Model,
                    _ => return None,
                };
                Some(Listed {
                    kind,
                    id: listed.id,
                    schemas: listed.schemas,
                    files: listed.files,
                })
            })
            .collect();
        Ok(Listing {
            entries,
            skipped: listing.skipped,
        })
    }

    /// Returns Gulliver's workspace, once it is known to hold the schema or model asked about.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when no file on the library declares the id, and [`Error::Project`]
    /// when Gulliver cannot read the library.
    fn workspace_with(&mut self, kind: files::Kind, id: &str) -> Result<&mut Workspace, Error> {
        let workspace = self.standing.workspace().map_err(problem)?;
        if workspace.part_paths(kind, id).is_empty() {
            return Err(Error::NotFound(format!(
                "there is no {} named `{id}` on the library. `library` lists what is.",
                kind.word()
            )));
        }
        Ok(workspace)
    }

    /// Runs a SELECT over a schema or a model, by id.
    pub fn select(&mut self, schema: bool, id: &str, sparql: &str) -> Result<Table, Error> {
        let kind = gulliver_kind(schema);
        let answer = self.workspace_with(kind, id)?.query_id(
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
            QueryOutcome::Boolean(_) => Err(Error::Internal(
                "the query is an ASK; a SELECT is needed here".into(),
            )),
        }
    }

    /// A schema or a model, by id, as Gulliver's own `view` gives it: everything it holds and what
    /// it imports, less what it retracts.
    pub fn view(&mut self, schema: bool, id: &str) -> Result<Seen, Error> {
        let workspace = self.workspace_with(gulliver_kind(schema), id)?;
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
    pub fn parts(&mut self, schema: bool, id: &str) -> Result<Vec<PathBuf>, Error> {
        let workspace = self.standing.workspace().map_err(problem)?;
        Ok(workspace.part_paths(gulliver_kind(schema), id))
    }
}
