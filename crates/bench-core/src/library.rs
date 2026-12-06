//! What is on the library, as a person reads it: every schema and model with the files that make it
//! up, and, for one of them, its things grouped by package (DESIGN.md §5.3). A class's package is
//! what its schema says; an element's package is its class's.

use crate::kernel::{Kernel, short};
use crate::project::Project;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// What things with no package are listed under.
pub const NO_PACKAGE: &str = "No package";

/// Which file a part of the library is. Gulliver keeps each file of a schema or model as a part,
/// and a query's `GRAPH ?g` names the part that says something as `gulliver:model/<id>/<number>`:
/// the number is the file's place among the id's files. A model that takes something back is held
/// as one whole, with no file to name.
#[derive(Default)]
pub struct Parts {
    known: HashMap<(bool, String), Vec<String>>,
}

impl Parts {
    /// The file a part's name stands for, as the project shows it.
    pub fn file(&mut self, project: &Project, kernel: &mut Kernel, part: &str) -> Option<String> {
        let (kind, rest) = part.strip_prefix("gulliver:")?.split_once('/')?;
        let (id, number) = rest.rsplit_once('/')?;
        let schema = match kind {
            "schema" => true,
            "model" => false,
            _ => return None,
        };
        let files = self
            .known
            .entry((schema, id.to_string()))
            .or_insert_with(|| {
                kernel
                    .parts(schema, id)
                    .unwrap_or_default()
                    .iter()
                    .map(|path| project.shown(path))
                    .collect()
            });
        files.get(number.parse::<usize>().ok()?).cloned()
    }
}

/// A target as commands take it: `schema:@id` or `model:@id`.
pub fn target(text: &str) -> Result<(bool, &str), String> {
    match text.split_once(":@") {
        Some(("schema", id)) if !id.is_empty() => Ok((true, id)),
        Some(("model", id)) if !id.is_empty() => Ok((false, id)),
        _ => Err(format!(
            "`{text}` is not a target. A target is a schema or a model on the library, with its \
             kind: `schema:@id` or `model:@id`. `library` lists them."
        )),
    }
}

/// Every test file under a directory, in name order.
fn test_files(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            test_files(&path, found);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.ends_with(".test.yaml")
                    || name.ends_with(".test.yml")
                    || name.ends_with(".test.json")
            })
        {
            found.push(path);
        }
    }
}

/// The library: its schemas and models with their files, common's tests, and any file that could
/// not be read.
pub fn listed(project: &Project, kernel: &Kernel) -> Result<Value, String> {
    let listing = kernel.listing()?;
    let ids: Vec<Value> = listing["ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|id| matches!(id["kind"].as_str(), Some("schema" | "model")))
        .map(|id| {
            let (kind, name) = (
                id["kind"].as_str().unwrap_or_default(),
                id["id"].as_str().unwrap_or_default(),
            );
            let files: Vec<String> = id["files"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|file| project.shown(Path::new(file)))
                .collect();
            json!({
                "kind": kind,
                "id": name,
                "target": format!("{kind}:@{name}"),
                "files": files,
                "schemas": id["schemas"].as_array().cloned().unwrap_or_default(),
            })
        })
        .collect();
    let mut tests = Vec::new();
    test_files(&project.tests, &mut tests);
    Ok(json!({
        "ids": ids,
        "tests": tests.iter().map(|path| project.shown(path)).collect::<Vec<_>>(),
        "skipped": listing["skipped"].as_array().cloned().unwrap_or_default(),
    }))
}

const CLASSES: &str = "SELECT ?class ?package WHERE { ?class a rdfs:Class . OPTIONAL { ?class \
    gul:package ?package } } ORDER BY ?class";
/// Every element with its class, its class's package, and its name if it has a property called
/// `name`.
const ELEMENTS: &str = r#"SELECT ?element ?class ?package ?name WHERE {
  ?element a ?class . ?class a rdfs:Class .
  OPTIONAL { ?class gul:package ?package }
  OPTIONAL { ?element ?says ?name . FILTER(isLiteral(?name) && REGEX(STR(?says), "[#/]name$")) }
} ORDER BY ?element"#;

/// One schema's classes, or one model's elements, grouped by package: packages in name order, the
/// things in each in name order, and what has no package last.
pub fn contents(kernel: &mut Kernel, named: &str) -> Result<Value, String> {
    let (schema, id) = target(named)?;
    let table = kernel.select(schema, id, if schema { CLASSES } else { ELEMENTS })?;
    let mut packages: BTreeMap<(bool, String), Vec<Value>> = BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    for row in &table.rows {
        let cell = |at: usize| row.get(at).and_then(|cell| cell.as_deref());
        let Some(thing) = cell(0) else { continue };
        if !seen.insert(thing.to_string()) {
            continue;
        }
        let (class, package, name) = if schema {
            ("class", cell(1), None)
        } else {
            (cell(1).map(short).unwrap_or_default(), cell(2), cell(3))
        };
        let key = (package.is_none(), package.unwrap_or(NO_PACKAGE).to_string());
        packages.entry(key).or_default().push(json!({
            "id": thing,
            "short": short(thing),
            "name": name.unwrap_or(short(thing)),
            "class": class,
        }));
    }
    let count: usize = packages.values().map(Vec::len).sum();
    let packages: Vec<Value> = packages
        .into_iter()
        .map(|((unpackaged, name), mut things)| {
            things.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
            json!({ "name": name, "unpackaged": unpackaged, "things": things })
        })
        .collect();
    Ok(json!({
        "target": named,
        "kind": if schema { "schema" } else { "model" },
        "id": id,
        "count": count,
        "packages": packages,
    }))
}
