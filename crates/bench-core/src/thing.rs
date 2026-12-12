//! One thing, as the properties pane shows it (DESIGN.md §5.4): what it is, its properties with the
//! file that says each, and its links out and in, each of them another thing to select.
//!
//! The page asks this for whatever is selected and draws the answer as it comes: a class and an
//! element answer in the same shape. It is read in one version, and says what became of the
//! thing since another.

use crate::Error;
use crate::compare::{Comparison, ThingCompared};
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Parts, Target};
use crate::project::Project;
use crate::texts::{Mention, written};
use crate::variant::Variant;
use crate::views::{self, Whole};
use bench_view::{Link, LinkKind, Node};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use ts_rs::TS;

/// What `thing` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The schema or model the thing is in, with its kind: `schema:@id` or `model:@id`. `library`
    /// lists them.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. `variants` lists them. Common if not
    /// said.
    #[serde(default)]
    pub variant: Variant,
    /// The version to say what became of it since: `common`, or a variant's name. Common if not
    /// said, for a thing read in a variant.
    #[serde(default)]
    pub against: Option<Variant>,
    /// The thing: its id in full, the last part of its id, or its name. `contents` lists them.
    pub id: String,
}

impl Ask {
    /// Returns the version the thing is set beside: the one asked for, or common for a thing
    /// read in a variant. `None` for a thing read in common with nothing asked for.
    pub fn set_beside(&self) -> Option<Variant> {
        match (&self.against, &self.variant) {
            (Some(against), _) => Some(against.clone()),
            (None, Variant::Named(_)) => Some(Variant::Common),
            (None, Variant::Common) => None,
        }
    }
}

/// Which version a thing was read in, and what became of it since another.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ThingVersions {
    /// The version that was read: `common`, or a variant's name.
    #[ts(as = "String")]
    pub variant: Variant,
    /// The version it is set beside. Only a thing read in common, with nothing asked for, is
    /// set beside nothing.
    #[ts(as = "Option<String>")]
    pub against: Option<Variant>,
    /// What became of the thing from that version to the one read, with each way in which it
    /// differs: what `compare` says of it. Nothing for a thing that is the same in both.
    pub change: Option<ThingCompared>,
}

/// The property that says what class an element is of.
const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
/// The property that says what a class is for.
const COMMENT: &str = "http://www.w3.org/2000/01/rdf-schema#comment";
/// The name, in short, of the property that says one class is a kind of another.
const SUBCLASS: &str = "subClassOf";
/// Every property a schema's classes are given, with the file that says it and what it is for.
const SHAPES: &str = "SELECT ?g ?class ?p ?about WHERE { GRAPH ?g { ?s sh:targetClass ?class ; \
    sh:property ?ps . ?ps sh:path ?p . OPTIONAL { ?ps sh:description ?about } } }";

/// What `thing` answers: one class or element, as the properties pane shows it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ThingDetails {
    /// The target it was found in.
    pub target: String,
    /// Whether it is a class or an element.
    pub kind: ThingKind,
    /// Its id in full.
    pub id: String,
    /// The last part of its id.
    pub short: String,
    /// Its name in full, however a picture has to cut it short.
    pub name: String,
    /// An element's class. A class has none.
    pub class: Option<ElementClass>,
    /// The package it is in: a class's own, or an element's class's.
    pub package: Option<String>,
    /// What a class is for, as its schema says.
    pub about: Option<String>,
    /// The files that say anything of it, as the project shows them.
    pub files: Vec<String>,
    /// A class's properties, its own and then those it inherits. An element's values, its name and
    /// description first.
    pub properties: Vec<Property>,
    /// Its links to other things.
    pub out: Vec<Linked>,
    /// Other things' links to it.
    #[serde(rename = "in")]
    pub into: Vec<Linked>,
    /// The name of the view that shows it with what is around it.
    pub around: &'static str,
    /// A link to it, as a text writes one: `[Evening clinic](@corner-clinic#svc-evening)`.
    pub link: String,
    /// The places the version's texts link to it. `thing` fills this in for the person asking.
    pub mentioned: Vec<Mention>,
    /// Which version this is of, and what became of the thing since the version it is set
    /// beside.
    pub versions: ThingVersions,
}

impl ThingDetails {
    /// Says what became of the thing since the version `against`: `comparison` is of its
    /// target, from that version to the one the thing was read in.
    pub fn compared(mut self, against: Variant, comparison: &Comparison) -> ThingDetails {
        self.versions.change = comparison.of(&self.id).cloned();
        self.versions.against = Some(against);
        self
    }
}

/// Whether a thing is a class of a schema or an element of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum ThingKind {
    /// A class of a schema.
    Class,
    /// An element of a model.
    Element,
}

/// The class of an element.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ElementClass {
    /// The class's id in full.
    pub id: String,
    /// The last part of the class's id.
    pub name: String,
    /// The schema that has the class, as a target to open. Absent when none of the model's schemas
    /// has it.
    pub target: Option<String>,
}

/// One property of a thing. For a class it is a property the class is given, and `value` is its
/// range; for an element it is a value the element has.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Property {
    /// The property's name.
    pub name: String,
    /// A class's property's range, or an element's property's value.
    pub value: String,
    /// For a class's property that may have more than one value: how many.
    pub note: Option<&'static str>,
    /// What a class's property is for, as the schema says.
    pub about: Option<String>,
    /// The name of the class a property is inherited from. Absent for a thing's own.
    pub from: Option<String>,
    /// The class a class's property refers to.
    pub to: Option<RefersTo>,
    /// Where the property is said.
    #[serde(flatten)]
    pub source: Source,
}

/// The class a property refers to.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct RefersTo {
    /// The class's id in full.
    pub id: String,
    /// The class's name.
    pub label: String,
}

/// A link to or from a thing, with the thing at its other end.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Linked {
    /// The link's name: a property, a relationship, `extends` or `extended by`.
    pub name: String,
    /// The id of the thing at the other end.
    pub id: String,
    /// The name of the thing at the other end.
    pub label: String,
    /// What the thing at the other end is: a class's package, or an element's class.
    pub kind: Option<String>,
    /// Where the link is said.
    #[serde(flatten)]
    pub source: Source,
}

/// Where something is said: the file that says it, and whose that file is.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Source {
    /// The file, as the project shows it. Absent when Gulliver cannot say which file it was.
    pub file: Option<String>,
    /// Whose the file is. Absent when there is no file.
    #[serde(rename = "where")]
    pub owner: Option<Owner>,
}

/// Whose a file is: which of the three places a variant is read from it lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Owner {
    /// What everyone works from.
    Common,
    /// A shared variant: `variants/<name>/`.
    Variant,
    /// The person's own changes: `changes/<person>/<name>/`.
    Mine,
}

impl Source {
    /// Returns the source that is a file of the project, or no source when there is no file. Whose
    /// the file is, is told by the folder it lies in.
    fn of(project: &Project, file: Option<String>) -> Source {
        let within = |folder: &std::path::Path| {
            let folder = format!("{}/", project.shown(folder));
            file.as_ref().is_some_and(|file| file.starts_with(&folder))
        };
        let owner = if within(&project.changes) {
            Owner::Mine
        } else if within(&project.variants) {
            Owner::Variant
        } else {
            Owner::Common
        };
        Source {
            owner: file.as_ref().map(|_| owner),
            file,
        }
    }
}

/// Writes an IRI as a query does. Ids come from Gulliver, but nothing that could close the brackets
/// goes into a query.
///
/// # Errors
///
/// [`Error::Project`] when the id holds a character an IRI in a query cannot.
fn written(iri: &str) -> Result<String, Error> {
    if iri.is_empty()
        || iri.chars().any(|c| {
            c.is_whitespace() || matches!(c, '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`' | '\\')
        })
    {
        return Err(Error::Project(format!(
            "`{iri}` cannot be asked about: it is not written as an id"
        )));
    }
    Ok(format!("<{iri}>"))
}

/// The place of an element's property among its properties: its name, then its description, then
/// the rest.
fn rank(property: &str) -> u8 {
    match property {
        "name" => 0,
        "description" => 1,
        _ => 2,
    }
}

/// One statement about a thing: a property and its value, with the file that says so.
struct Statement {
    file: Option<String>,
    /// The place of the part that says it among the files Gulliver reads: a later part is a
    /// higher number.
    order: usize,
    /// The property's id in full.
    property: String,
    value: String,
    /// Whether the value is a literal, and not another thing.
    literal: bool,
}

/// Which file says each link to a thing, by the id of the thing the link is from and the link's
/// name.
type Incoming = HashMap<(String, String), Option<String>>;

/// What a schema says of one property of one class.
#[derive(Clone, Default)]
struct Shape {
    /// The file that gives the class the property.
    file: Option<String>,
    /// What the property is for.
    about: Option<String>,
}

/// What a schema says of every property, by the class's id and the property's name.
type Shapes = HashMap<(String, String), Shape>;

/// Reads what the library says of a target, and which file says each thing.
struct Sources<'a> {
    project: &'a Project,
    kernel: &'a mut Kernel,
    target: &'a Target,
    parts: Parts,
}

impl Sources<'_> {
    /// Returns the file a part of the library is, as the project shows it.
    fn file(&mut self, part: &str) -> Option<String> {
        self.parts.file(self.project, self.kernel, part)
    }

    /// Reads everything said of a thing, each statement with the file that says it. `iri` is the
    /// thing's id as a query writes it.
    fn said_of(&mut self, iri: &str) -> Result<Vec<Statement>, Error> {
        // What is said is asked of the whole, where what a later part took away is gone; which
        // part says it is asked of the parts, which keep everything they wrote.
        let query = format!(
            "SELECT ?g ?p ?o (isLiteral(?o) AS ?literal) WHERE {{ {iri} ?p ?o . \
             OPTIONAL {{ GRAPH ?g {{ {iri} ?p ?o }} }} }}"
        );
        let rows = self.kernel.select(self.target, &query)?.rows;
        let mut said: Vec<Statement> = Vec::new();
        for row in rows {
            let mut cells = row.into_iter();
            let part = cells.next().flatten();
            let (Some(Some(property)), Some(Some(value)), Some(Some(literal))) =
                (cells.next(), cells.next(), cells.next())
            else {
                continue;
            };
            let order = part
                .as_deref()
                .and_then(|part| part.rsplit('/').next()?.parse().ok());
            let statement = Statement {
                file: part.and_then(|part| self.file(&part)),
                order: order.unwrap_or(0),
                property,
                value,
                literal: literal == "true",
            };
            // A value two parts give is said once, by the later.
            let same = |held: &&mut Statement| {
                held.property == statement.property && held.value == statement.value
            };
            match said.iter_mut().find(same) {
                Some(held) if held.order < statement.order => *held = statement,
                Some(_) => {}
                None => said.push(statement),
            }
        }
        Ok(said)
    }

    /// Reads which file says each link to a thing. `iri` is the thing's id as a query writes it.
    fn said_to(&mut self, iri: &str) -> Result<Incoming, Error> {
        let query = format!("SELECT ?g ?s ?p WHERE {{ GRAPH ?g {{ ?s ?p {iri} }} }}");
        let rows = self.kernel.select(self.target, &query)?.rows;
        let link = |row: Vec<Option<String>>| {
            let mut cells = row.into_iter();
            let (part, subject, property) = (cells.next()??, cells.next()??, cells.next()??);
            Some(((subject, short(&property).to_string()), self.file(&part)))
        };
        Ok(rows.into_iter().filter_map(link).collect())
    }

    /// Reads what a schema says of every property of every class: the file that gives the class
    /// the property, and what the property is for.
    fn shapes(&mut self) -> Result<Shapes, Error> {
        let mut shapes = Shapes::new();
        for row in self.kernel.select(self.target, SHAPES)?.rows {
            let mut cells = row.into_iter();
            let (Some(Some(part)), Some(Some(class)), Some(Some(property))) =
                (cells.next(), cells.next(), cells.next())
            else {
                continue;
            };
            let shape = Shape {
                file: self.file(&part),
                about: cells.next().flatten(),
            };
            shapes.insert((class, short(&property).to_string()), shape);
        }
        Ok(shapes)
    }

    /// Finds the class of an element, and the schema that has it: a click away. `class` is the
    /// class's id in full.
    fn class_of_element(&mut self, class: &str) -> Result<ElementClass, Error> {
        let model = self.target;
        let schemas: Vec<String> = self
            .kernel
            .listing()?
            .entries
            .into_iter()
            .filter(|listed| listed.target == *model)
            .flat_map(|listed| listed.schemas)
            .collect();
        let asked = format!(
            "SELECT ?class WHERE {{ ?class a rdfs:Class . FILTER(?class = {}) }}",
            written(class)?
        );
        let home = schemas.iter().map(|id| Target::schema(id)).find(|schema| {
            self.kernel
                .select(schema, &asked)
                .is_ok_and(|table| !table.rows.is_empty())
        });
        Ok(ElementClass {
            id: class.to_string(),
            name: short(class).to_string(),
            target: home.map(|schema| schema.to_string()),
        })
    }
}

/// One thing, with everything read about it that a class and an element both need.
struct About<'a> {
    /// The open project, which says whose each file is.
    project: &'a Project,
    /// Whether it is in a schema or a model.
    kind: Kind,
    /// Everything in its target.
    whole: &'a Whole,
    /// The thing itself.
    node: &'a Node,
    /// The things of its target, by id.
    by_id: HashMap<&'a str, &'a Node>,
    /// What is said of it.
    of_it: Vec<Statement>,
    /// Which file says each link to it.
    to_it: Incoming,
}

impl About<'_> {
    /// Describes a link by the thing at its other end: enough to show that thing and to select it.
    fn linked(&self, name: &str, other: &str, file: Option<String>) -> Linked {
        let found = self.by_id.get(other);
        let label = self.whole.name.get(other).cloned();
        let label = label.or_else(|| found.map(|node| node.label.clone()));
        let kind = match self.kind {
            Kind::Schema => self.whole.package.get(other).cloned(),
            Kind::Model => found.and_then(|node| node.kind.clone()),
        };
        Linked {
            name: name.to_string(),
            id: other.to_string(),
            label: label.unwrap_or_else(|| short(other).to_string()),
            kind,
            source: Source::of(self.project, file),
        }
    }

    /// Returns the file that says the thing has this value of this property, named in short.
    fn file_saying(&self, property: &str, value: &str) -> Option<String> {
        let said = |statement: &&Statement| {
            short(&statement.property) == property && statement.value == value
        };
        self.of_it.iter().find(said)?.file.clone()
    }

    /// Returns the file that says the thing `from` has a link of this name to this one.
    fn file_linking(&self, from: &str, name: &str) -> Option<String> {
        let key = (from.to_string(), name.to_string());
        self.to_it.get(&key).cloned().flatten()
    }

    /// Returns the value this property was last given, the property named by its id in full.
    /// Gulliver keeps every description the parts of a schema give a class; the one a person
    /// means is the one said last.
    fn value_of(&self, property: &str) -> Option<&String> {
        let said = self.of_it.iter().filter(|said| said.property == property);
        said.max_by_key(|said| said.order).map(|said| &said.value)
    }

    /// Returns the links that leave the thing.
    fn leaving(&self) -> impl Iterator<Item = &Link> {
        let links = self.whole.graph.links.iter();
        links.filter(|link| link.from == self.node.id)
    }

    /// Returns the links that reach the thing.
    fn reaching(&self) -> impl Iterator<Item = &Link> {
        let links = self.whole.graph.links.iter();
        links.filter(|link| link.to == self.node.id)
    }

    /// Describes an element: its literal properties, its name and description first; its links,
    /// which are the model's links; and its class.
    fn element(&self, sources: &mut Sources) -> Result<Told, Error> {
        let literal = |said: &&Statement| said.literal && said.property != TYPE;
        let mut properties: Vec<Property> = self
            .of_it
            .iter()
            .filter(literal)
            .map(|said| Property {
                name: short(&said.property).to_string(),
                value: said.value.clone(),
                source: Source::of(self.project, said.file.clone()),
                ..Property::default()
            })
            .collect();
        properties.sort_by(|a, b| {
            (rank(&a.name), &a.name, &a.value).cmp(&(rank(&b.name), &b.name, &b.value))
        });
        let name = |link: &Link| link.label.clone().unwrap_or_default();
        let out = self.leaving().map(|link| {
            let file = self.file_saying(&name(link), &link.to);
            self.linked(&name(link), &link.to, file)
        });
        let into = self.reaching().map(|link| {
            let file = self.file_linking(&link.from, &name(link));
            self.linked(&name(link), &link.from, file)
        });
        let class = match self.value_of(TYPE) {
            Some(class) => Some(sources.class_of_element(class)?),
            None => None,
        };
        Ok(Told {
            properties,
            out: out.collect(),
            into: into.collect(),
            about: None,
            class,
        })
    }

    /// Describes a class: every property it has or inherits, with the class each comes from; what
    /// it extends and refers to; what extends it and refers to it.
    fn class(&self, sources: &mut Sources) -> Result<Told, Error> {
        let shapes = sources.shapes()?;
        let shape = |class: &str, link: &Link| {
            let key = (class.to_string(), link.label.clone().unwrap_or_default());
            shapes.get(&key).and_then(|shape| shape.file.clone())
        };
        let extends = |link: &Link| link.kind == LinkKind::Extends;
        let out = self.leaving().map(|link| {
            if extends(link) {
                let file = self.file_saying(SUBCLASS, &link.to);
                self.linked("extends", &link.to, file)
            } else {
                let name = link.label.as_deref().unwrap_or_default();
                self.linked(name, &link.to, shape(&self.node.id, link))
            }
        });
        let into = self.reaching().map(|link| {
            if extends(link) {
                let file = self.file_linking(&link.from, SUBCLASS);
                self.linked("extended by", &link.from, file)
            } else {
                let name = link.label.as_deref().unwrap_or_default();
                self.linked(name, &link.from, shape(&link.from, link))
            }
        });
        Ok(Told {
            properties: self.own_and_inherited(&shapes),
            out: out.collect(),
            into: into.collect(),
            about: self.value_of(COMMENT).cloned(),
            class: None,
        })
    }

    /// Lists a class's own properties, then each ancestor's, nearest first. A loop of parents is
    /// walked once.
    fn own_and_inherited(&self, shapes: &Shapes) -> Vec<Property> {
        let links = &self.whole.graph.links;
        let parents = |class: &str| {
            let extends = links
                .iter()
                .filter(move |link| link.kind == LinkKind::Extends && link.from == class);
            extends.map(|link| link.to.clone()).collect::<Vec<_>>()
        };
        let mut properties = Vec::new();
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([self.node.id.clone()]);
        while let Some(at) = queue.pop_front() {
            if !seen.insert(at.clone()) {
                continue;
            }
            if let Some(class) = self.by_id.get(at.as_str()) {
                let inherited = (at != self.node.id).then(|| class.label.clone());
                let rows = class.rows.iter();
                properties.extend(rows.map(|row| self.property(class, row, &inherited, shapes)));
            }
            queue.extend(parents(&at));
        }
        properties
    }

    /// Describes one property a class is given: a row of the class's box, with what the schema
    /// says of it. `inherited` names the class it comes from, when that is not the thing itself.
    fn property(
        &self,
        class: &Node,
        row: &bench_view::Row,
        inherited: &Option<String>,
        shapes: &Shapes,
    ) -> Property {
        let key = (class.id.clone(), row.name.clone());
        let shape = shapes.get(&key).cloned().unwrap_or_default();
        let to = row.to.as_ref().map(|to| {
            let label = self.by_id.get(to.as_str()).map(|class| class.label.clone());
            RefersTo {
                id: to.clone(),
                label: label.unwrap_or_else(|| short(to).to_string()),
            }
        });
        Property {
            name: row.name.clone(),
            value: row.value.clone(),
            note: row.many.then_some("any number"),
            about: shape.about,
            from: inherited.clone(),
            to,
            source: Source::of(self.project, shape.file),
        }
    }
}

/// What is told of a thing that differs between a class and an element.
struct Told {
    properties: Vec<Property>,
    out: Vec<Linked>,
    into: Vec<Linked>,
    about: Option<String>,
    class: Option<ElementClass>,
}

/// Finds the thing a person means by `said` in everything a target holds: its id in full, the last
/// part of its id, or its name, which may be longer than its box shows.
fn found<'a>(whole: &'a Whole, said: &str) -> Option<&'a Node> {
    let by_full_name = || {
        let named = whole.name.iter().find(|(_, name)| *name == said);
        named.and_then(|(id, _)| views::named(&whole.graph, id))
    };
    views::named(&whole.graph, said).or_else(by_full_name)
}

/// Describes one thing of a target.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library or holds no such thing;
/// [`Error::Project`] when Gulliver cannot read it.
pub fn thing(project: &Project, kernel: &mut Kernel, ask: &Ask) -> Result<ThingDetails, Error> {
    let Ask {
        target, id: said, ..
    } = ask;
    let whole = views::whole(kernel, target, "name")?;
    let Some(node) = found(&whole, said) else {
        return Err(Error::NotFound(format!(
            "`{said}` is not in {target}. `contents` lists what is, by package; a thing is named \
             by its id, the last part of its id, or its name."
        )));
    };
    let mut sources = Sources {
        project,
        kernel,
        target,
        parts: Parts::default(),
    };
    let iri = written(&node.id)?;
    let things = whole.graph.things().into_iter();
    let about = About {
        project,
        kind: target.kind,
        whole: &whole,
        node,
        by_id: things.map(|thing| (thing.id.as_str(), thing)).collect(),
        of_it: sources.said_of(&iri)?,
        to_it: sources.said_to(&iri)?,
    };
    let (kind, told) = match target.kind {
        Kind::Schema => (ThingKind::Class, about.class(&mut sources)?),
        Kind::Model => (ThingKind::Element, about.element(&mut sources)?),
    };
    let files: BTreeSet<&String> = about
        .of_it
        .iter()
        .filter_map(|said| said.file.as_ref())
        .collect();
    Ok(ThingDetails {
        target: target.to_string(),
        kind,
        id: node.id.clone(),
        short: short(&node.id).to_string(),
        name: whole.name.get(&node.id).unwrap_or(&node.label).clone(),
        class: told.class,
        package: whole.package.get(&node.id).cloned(),
        about: told.about,
        files: files.into_iter().cloned().collect(),
        properties: told.properties,
        out: told.out,
        into: told.into,
        around: views::around_a(target.kind).name,
        link: written::link(
            &target.id,
            &node.id,
            whole.name.get(&node.id).unwrap_or(&node.label),
        ),
        mentioned: Vec::new(),
        versions: ThingVersions {
            variant: ask.variant.clone(),
            ..ThingVersions::default()
        },
    })
}
