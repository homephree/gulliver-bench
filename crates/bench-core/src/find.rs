//! Finding a thing anywhere on the library by its name or its id.

use crate::Error;
use crate::kernel::Kernel;
use crate::library::{self, Kind, Thing};
use crate::marks::Marks;
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The most things one answer lists.
const MOST: usize = 50;

/// What `find` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// What to look for: part of a thing's name or of its id. Capitals do not matter.
    pub text: String,
    /// Which version to read: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub variant: Variant,
}

/// What `find` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Found {
    /// What was looked for.
    pub text: String,
    /// The things found: those whose name begins with the text first, then in the library's order.
    pub hits: Vec<Hit>,
    /// Whether there were more than are listed.
    pub more: bool,
}

/// One thing found.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Hit {
    /// The schema or model it is in, as a command takes it.
    pub target: String,
    /// Whether that is a schema or a model.
    pub kind: Kind,
    /// The package it is in.
    pub package: String,
    /// The thing.
    pub thing: Thing,
}

/// Finds every class and element whose name or id holds the text.
///
/// # Errors
///
/// [`Error::Invalid`] when there is nothing to look for, and [`Error::Project`] when Gulliver
/// cannot read the library.
pub fn find(kernel: &mut Kernel, ask: &Ask) -> Result<Found, Error> {
    let text = ask.text.trim().to_lowercase();
    if text.is_empty() {
        return Err(Error::Invalid(
            "`find` needs something to look for: part of a name or of an id.".into(),
        ));
    }
    let holds = |thing: &Thing| {
        thing.name.to_lowercase().contains(&text) || thing.short.to_lowercase().contains(&text)
    };
    let mut hits = Vec::new();
    for listed in kernel.listing()?.entries {
        // One schema or model that cannot be read does not stop the others being searched.
        let Ok(contents) = library::contents(kernel, &listed.target, &Marks::default()) else {
            continue;
        };
        for package in contents.packages {
            let found = package.things.into_iter().filter(holds);
            hits.extend(found.map(|thing| Hit {
                target: contents.target.clone(),
                kind: contents.kind,
                package: package.name.clone(),
                thing,
            }));
        }
    }
    hits.sort_by_key(|hit| !hit.thing.name.to_lowercase().starts_with(&text));
    let more = hits.len() > MOST;
    hits.truncate(MOST);
    Ok(Found {
        text: ask.text.trim().to_string(),
        hits,
        more,
    })
}
