//! The digest of a schema (DESIGN.md §7): every class and every property, with what each is for,
//! made from the schema as Gulliver resolves it and never written by hand. It is what an agent is
//! told so that it writes a model in the schema's own words.

use crate::Error;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::variant::Variant;
use crate::views::{self, Shown, TextLink, TextSection, TextThing};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write;
use ts_rs::TS;

/// Every description a schema gives its classes.
const CLASSES: &str = "SELECT ?class ?about WHERE { ?class rdfs:comment ?about }";
/// Every description a schema gives a property of a class.
const PROPERTIES: &str = "SELECT ?class ?p ?about WHERE { ?s sh:targetClass ?class ; \
    sh:property ?ps . ?ps sh:path ?p ; sh:description ?about }";
/// The link that says one class is a kind of another.
const EXTENDS: &str = "extends";

/// How much of a schema a digest says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Detail {
    /// Every class with what it is for, and every property with what it holds.
    #[default]
    Full,
    /// The packages and the names of their classes, and nothing else.
    Names,
}

/// What `digest` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The schema, with its kind: `schema:@id`. `library` lists them, and says which schemas a
    /// model is written against.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    #[schemars(with = "Option<String>")]
    pub variant: Variant,
    /// One package, by name, to say only that. Every package if not said.
    pub package: Option<String>,
    /// How much to say: `full`, or `names` for the packages and class names alone. `full` if not
    /// said.
    #[serde(default)]
    pub detail: Detail,
}

/// What `digest` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Digest {
    /// The schema.
    pub target: String,
    /// The version that was read.
    pub variant: String,
    /// How many classes the digest says.
    pub classes: usize,
    /// The digest, in Markdown: a heading for each package, a line for each class, and under it
    /// a line for each property.
    pub markdown: String,
}

/// What a schema says its classes and properties are for.
struct About {
    /// Each class's description, by its id.
    classes: HashMap<String, String>,
    /// Each property's description, by its class's id and its own name.
    properties: HashMap<(String, String), String>,
}

impl About {
    fn read(kernel: &mut Kernel, target: &Target) -> Result<About, Error> {
        let mut about = About {
            classes: HashMap::new(),
            properties: HashMap::new(),
        };
        for row in kernel.select(target, CLASSES)?.rows {
            if let [Some(class), Some(said)] = row.as_slice() {
                about.classes.insert(class.clone(), said.clone());
            }
        }
        for row in kernel.select(target, PROPERTIES)?.rows {
            if let [Some(class), Some(property), Some(said)] = row.as_slice() {
                let key = (class.clone(), short(property).to_string());
                about.properties.insert(key, said.clone());
            }
        }
        Ok(about)
    }

    /// Writes one class: its name, what it is a kind of and what it is for, then its properties.
    fn class(&self, class: &TextThing, out: &mut String) {
        let kinds: Vec<&str> = class.links.iter().filter_map(parent).collect();
        let _ = write!(out, "- **{}**", class.name);
        if !kinds.is_empty() {
            let _ = write!(out, " (a kind of {})", kinds.join(", "));
        }
        if let Some(said) = self.classes.get(&class.id) {
            let _ = write!(out, ": {}", one_line(said));
        }
        out.push('\n');
        for property in &class.says {
            let _ = write!(out, "    - {}: {}", property.name, property.value);
            if let Some(said) = self
                .properties
                .get(&(class.id.clone(), property.name.clone()))
            {
                let _ = write!(out, " ({})", one_line(said));
            }
            out.push('\n');
        }
    }
}

/// Returns the name of the class a link says this one is a kind of, if that is what it says.
fn parent(link: &TextLink) -> Option<&str> {
    (link.name == EXTENDS).then_some(link.to_name.as_str())
}

/// Returns a description as one line of text.
fn one_line(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Writes one package: its heading, then its classes in full or by name.
fn package(section: &TextSection, about: &About, detail: Detail, out: &mut String) {
    let _ = writeln!(out, "\n## {} ({})\n", section.title, section.things.len());
    match detail {
        Detail::Names => {
            let names: Vec<&str> = section.things.iter().map(|c| c.name.as_str()).collect();
            let _ = writeln!(out, "{}", names.join(", "));
        }
        Detail::Full => section
            .things
            .iter()
            .for_each(|class| about.class(class, out)),
    }
}

/// Says a schema whole, or one package of it.
///
/// # Errors
///
/// [`Error::Invalid`] for a model, which has no classes of its own; [`Error::NotFound`] when the
/// schema is not on the library, or has no package of the name asked for.
pub fn digest(project: &Project, kernel: &mut Kernel, ask: &Ask) -> Result<Digest, Error> {
    let target = &ask.target;
    if target.kind == Kind::Model {
        return Err(Error::Invalid(format!(
            "a digest is of a schema, and `{target}` is a model. `library` says which schemas it \
             is written against, and `contents` lists what it holds."
        )));
    }
    let as_text = views::Ask::of(target, &ask.variant, Some("text"), None);
    let Shown::Words(text) = views::view(project, kernel, &as_text, None)? else {
        return Err(Error::Internal("a schema's text is not words".into()));
    };
    let wanted = |section: &&TextSection| {
        let only = ask.package.as_deref();
        only.is_none_or(|only| only == section.title)
    };
    let packages: Vec<&TextSection> = text.sections.iter().filter(wanted).collect();
    if let (Some(name), true) = (&ask.package, packages.is_empty()) {
        let known: Vec<&str> = text.sections.iter().map(|s| s.title.as_str()).collect();
        return Err(Error::NotFound(format!(
            "`{target}` has no package named `{name}`. Its packages: {}.",
            known.join(", ")
        )));
    }
    let about = About::read(kernel, target)?;
    let classes: usize = packages.iter().map(|package| package.things.len()).sum();
    let mut markdown = format!("# Schema {}: {classes} classes\n", target.id);
    for section in packages {
        package(section, &about, ask.detail, &mut markdown);
    }
    Ok(Digest {
        target: target.to_string(),
        variant: ask.variant.to_string(),
        classes,
        markdown,
    })
}
