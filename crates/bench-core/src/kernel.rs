//! Gulliver, linked in. This is the only module that touches the kernel; everything it returns is plain data.
//!
//! A `Kernel` is one loaded library: Gulliver's standing workspace, opened in the directory of the library file and
//! never in the process's working directory, so several can be open at once and none depends on where the program
//! was started. `flags` are extra library entries; none means the library file's own. That is how a variant will be
//! read (DESIGN.md §4.1): a variant is a different library.

use gulliver::diagnostic::DiagnosticDocument;
use gulliver::model::files::Kind;
use gulliver::model::library::{LibraryRequest, list};
use gulliver::model::standing::Standing;
use gulliver::model::workspace::{Cell, QueryOutcome, QueryRequest};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn problem(document: DiagnosticDocument) -> String {
    document.diagnostics.iter().map(|d| d.message.trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

/// The last part of an IRI: after `#`, else after the last `/`.
pub fn short(iri: &str) -> &str {
    iri.rsplit_once('#').map(|(_, name)| name).or_else(|| iri.rsplit_once('/').map(|(_, name)| name)).unwrap_or(iri)
}

/// A SELECT's answer: each cell as text, IRIs in full; an unbound cell is `None`.
pub struct Table {
    pub rows: Vec<Vec<Option<String>>>,
}

pub struct Kernel {
    directory: PathBuf,
    flags: Vec<String>,
    standing: Standing,
}

impl Kernel {
    /// Loads the library found from `directory` (its `gulliver.yaml`), or the entries `flags` name in its place.
    pub fn open(directory: &Path, flags: &[String]) -> Result<Kernel, String> {
        let standing = Standing::open_in(directory, flags).map_err(problem)?;
        Ok(Kernel { directory: directory.to_path_buf(), flags: flags.to_vec(), standing })
    }

    /// Looks at the files again and rebuilds if any changed. The answer counts the rebuilds, so it changes when the
    /// library does.
    pub fn refresh(&mut self) -> Result<u64, String> {
        self.standing.refresh().map_err(problem)?;
        Ok(self.standing.generation())
    }

    /// What is on the library: Gulliver's own listing (entries, every id with its kind, schemas and files, and the
    /// files that could not be read), as data.
    pub fn listing(&self) -> Result<Value, String> {
        let listing = list(&LibraryRequest { flags: self.flags.clone(), root_file: None, also: Vec::new() }, &self.directory).map_err(problem)?;
        serde_json::to_value(&listing).map_err(|e| e.to_string())
    }

    /// Runs a SELECT over a schema or a model, by id.
    pub fn select(&mut self, schema: bool, id: &str, sparql: &str) -> Result<Table, String> {
        let kind = if schema { Kind::Schema } else { Kind::Model };
        let workspace = self.standing.workspace().map_err(problem)?;
        let answer = workspace.query_id(kind, id, &[], &QueryRequest { sparql: sparql.to_string(), own: false, edges: false });
        // Gulliver keeps warnings for its command line to print; a linked program has to take them or they pile up.
        let _ = gulliver::diagnostic::take_warnings();
        match answer.map_err(problem)?.outcome {
            QueryOutcome::Rows { rows, .. } => Ok(Table { rows: rows.into_iter().map(|row| row.into_iter().map(|cell| cell.as_ref().map(Cell::text)).collect()).collect() }),
            QueryOutcome::Boolean(_) => Err("the query is an ASK; a SELECT is needed here".into()),
        }
    }
}
