//! A question asked of a schema or a model in SPARQL (DESIGN.md §7): what an agent, or a person
//! at the command line, asks when no view answers it. Gulliver runs the query over what the
//! target is in the version read; nothing is written.

use crate::Error;
use crate::kernel::{Answered, Kernel};
use crate::library::Target;
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How many rows are answered when the call does not say.
const ROWS: usize = 200;

/// What `query` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The schema or model to ask, with its kind: `schema:@id` or `model:@id`.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    #[schemars(with = "Option<String>")]
    pub variant: Variant,
    /// The query: a SPARQL SELECT or ASK. `:` is the target's own namespace and `default:` a
    /// model's schema; the skill `querying` says how the data is shaped.
    pub query: String,
    /// The most rows to answer. 200 if not said.
    pub limit: Option<usize>,
}

/// What `query` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Queried {
    /// What was asked: the schema or model.
    pub target: String,
    /// The version that was read.
    pub variant: String,
    /// What was found.
    pub found: QueryAnswer,
    /// What did not stop the query but may mean it is wrong: chiefly a name that occurs nowhere,
    /// which is nearly always a wrong prefix or a misspelling.
    pub warnings: Vec<String>,
}

/// What a query found: a SELECT's rows, or an ASK's answer.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum QueryAnswer {
    /// A SELECT's answer.
    Rows {
        /// The variables, in the order the query names them.
        variables: Vec<String>,
        /// A row for each solution, a cell for each variable: text, with ids in full. A variable
        /// that is unbound in a row has no cell there.
        rows: Vec<Vec<Option<String>>>,
        /// How many more rows there are than the limit let through.
        left_out: usize,
    },
    /// An ASK's answer.
    Answer {
        /// Whether what was asked holds.
        holds: bool,
    },
}

impl QueryAnswer {
    /// Makes the answer of what Gulliver found, keeping no more rows than `limit`.
    fn of(answered: Answered, limit: usize) -> QueryAnswer {
        match answered {
            Answered::Holds(holds) => QueryAnswer::Answer { holds },
            Answered::Rows {
                variables,
                mut rows,
            } => {
                let left_out = rows.len().saturating_sub(limit);
                rows.truncate(limit);
                QueryAnswer::Rows {
                    variables,
                    rows,
                    left_out,
                }
            }
        }
    }
}

/// Asks a schema or a model a question in SPARQL.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Invalid`] when the
/// query cannot be run, with what Gulliver says of it.
pub fn query(kernel: &mut Kernel, ask: &Ask) -> Result<Queried, Error> {
    let queried = kernel.query(&ask.target, &ask.query)?;
    Ok(Queried {
        target: ask.target.to_string(),
        variant: ask.variant.to_string(),
        found: QueryAnswer::of(queried.answered, ask.limit.unwrap_or(ROWS)),
        warnings: queried.warnings,
    })
}
