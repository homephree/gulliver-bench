//! Gulliver, linked in. This is the only module that touches the kernel; everything it returns is
//! plain data.
//!
//! A `Kernel` is one loaded library: Gulliver's standing workspace, opened in the directory of the
//! library file and never in the process's working directory, so several can be open at once and
//! none depends on where the program was started. A [`Reading`] says which library: the library
//! file's own entries with folders read after them, which is how a variant is read (DESIGN.md
//! §4.1), or a list of files in place of the library file's entries.
//!
//! The types a schema or model file is written in are Gulliver's own, and are passed on from here
//! under the names the bench uses, so a change the bench writes is a file Gulliver reads.

use crate::Error;
use crate::library::{Kind, Target};
use gulliver::diagnostic::DiagnosticDocument;
use gulliver::model::files::{self, ModelFile, SchemaFile};
use gulliver::model::library::{LibraryRequest, list};
pub use gulliver::model::model_source::{
    ElementSource as ElementPart, LinkSource as LinkPart, ModelSource as ModelPart,
    UnsetSource as UnsetPart,
};
pub use gulliver::model::schema_source::{
    ClassSource as ClassPart, EnumSource as ListPart, PropertySource as PropertyPart,
    RelationshipSource as LinkTypePart, SchemaSource as SchemaPart,
};
use gulliver::model::standing::{self, Standing};
use gulliver::model::view::RawSelection;
use gulliver::model::workspace::{
    ApplicableViewpoint, Cell, QueryOutcome, QueryRequest, Workspace,
};
use gulliver::testing::{self, TestFormat, TestOptions};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use ts_rs::TS;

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
fn gulliver_kind(kind: Kind) -> files::Kind {
    match kind {
        Kind::Schema => files::Kind::Schema,
        Kind::Model => files::Kind::Model,
    }
}

/// The last part of an IRI: after `#`, else after the last `/`.
pub fn short(iri: &str) -> &str {
    iri.rsplit_once('#')
        .map(|(_, name)| name)
        .or_else(|| iri.rsplit_once('/').map(|(_, name)| name))
        .unwrap_or(iri)
}

/// A SELECT's answer.
pub struct Table {
    /// A row for each solution: each cell as text, IRIs in full; an unbound cell is `None`.
    pub rows: Vec<Vec<Option<String>>>,
}

/// What a query found.
pub enum Answered {
    /// A SELECT's answer: its variables, and a row for each solution, each cell as text with
    /// IRIs in full; an unbound cell is `None`.
    Rows {
        /// The variables, in the order the query names them.
        variables: Vec<String>,
        /// A row for each solution.
        rows: Vec<Vec<Option<String>>>,
    },
    /// An ASK's answer: whether what it asks holds.
    Holds(bool),
}

/// A query's answer, with what Gulliver says is worth a second look.
pub struct Queried {
    /// What was found.
    pub answered: Answered,
    /// What did not stop the query but may mean it is wrong: chiefly names that occur nowhere.
    pub warnings: Vec<String>,
}

/// A schema or a model as Gulliver draws it: the things, and the links between them. A schema's
/// things are its classes, and a class's `kind` is its package (`Class` when it has none); a
/// model's are its elements, each with its class as `kind` and its literal properties as `details`.
pub struct Seen {
    /// The things, in the order of their ids.
    pub things: Vec<SeenThing>,
    /// The links between them, in the order of where they leave, their name and where they arrive.
    pub links: Vec<SeenLink>,
}

impl Seen {
    /// Puts things and links in an order of their own: things by id, and links by where they
    /// leave, their name and where they arrive. Gulliver gives both in the order its files say
    /// them. A schema or a model must read and draw the same however many files it is written
    /// in and in whatever order, or compacting a variant would move its pictures about.
    fn in_order(mut things: Vec<SeenThing>, mut links: Vec<SeenLink>) -> Seen {
        things.sort_by(|one, other| one.id.cmp(&other.id));
        links.sort_by(|one, other| {
            let (one, other) = (
                (&one.from, &one.name, &one.to),
                (&other.from, &other.name, &other.to),
            );
            one.cmp(&other)
        });
        Seen { things, links }
    }

    /// Returns the id, in full, of the thing a person names by its id or the last part of it.
    pub fn id_of(&self, named: &str) -> Option<String> {
        let ids = self.things.iter().map(|thing| &thing.id);
        ids.into_iter()
            .find(|id| *id == named || short(id) == short(named))
            .cloned()
    }
}

/// One class or element, as Gulliver draws it.
pub struct SeenThing {
    /// Its id, in full.
    pub id: String,
    /// A class's package, or an element's class, in full.
    pub kind: String,
    /// The name Gulliver shows it by.
    pub label: String,
    /// An element's literal properties, each with its values. A class has none.
    pub details: BTreeMap<String, Vec<String>>,
}

/// One link between two things, as Gulliver draws it.
pub struct SeenLink {
    /// The id of the thing it leaves.
    pub from: String,
    /// The id of the thing it arrives at.
    pub to: String,
    /// The link's name in full: a property or a relationship type, or `extends` between classes.
    pub name: String,
}

/// One of Gulliver's viewpoints that applies to a schema or a model: a saved choice of classes,
/// packages and kinds of link, kept in a file on the library.
pub struct SeenViewpoint {
    /// Its id, as `view` takes it.
    pub id: String,
    /// What a person reads for it.
    pub title: Option<String>,
    /// What it is for, as its file says.
    pub about: Option<String>,
    /// How many things of the target it keeps.
    pub things: usize,
    /// How many links between them it keeps.
    pub links: usize,
}

/// What is on the library, as Gulliver lists it.
#[derive(Default)]
pub struct Listing {
    /// Every schema and model, in Gulliver's order.
    pub entries: Vec<Listed>,
    /// One line for each file the library selects that could not be read.
    pub skipped: Vec<String>,
}

/// One schema or model on the library.
pub struct Listed {
    /// Which schema or model it is.
    pub target: Target,
    /// The ids of the schemas a model is written against. A schema has none.
    pub schemas: Vec<String>,
    /// The files that make it up, in the order Gulliver reads them.
    pub files: Vec<PathBuf>,
}

/// Which library a kernel reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reading {
    /// Entries read in place of the library file's own. With none, the library file's are read.
    pub instead: Vec<String>,
    /// Entries read after those: the folders of a variant, in the order they are read.
    pub after: Vec<String>,
}

/// The id of the model that is every model on the library together. No file of the project
/// declares it: the bench makes it, as a model that imports each of the others, so that Gulliver
/// reads them as one. A project that has a model of this id of its own keeps its own.
pub const ALL_MODELS: &str = "all-models";

/// The model that is every model together, as one kernel last gave it to Gulliver. Its file is
/// kept in a folder of the machine's own for passing files, never in the project: one folder for
/// each library read, used again whenever that library is read, so they do not pile up.
#[derive(Debug, Default)]
struct Together {
    /// What the file said when Gulliver last read it: empty until it first has.
    says: String,
}

impl Together {
    /// What the model says when it imports these models. It writes with the labels they write
    /// their schemas with, so a query of it says `default:` as a query of one of them does.
    fn of(models: &[&Listed]) -> String {
        let mut says = format!("id: {ALL_MODELS}\nschemas:\n");
        for (label, schema) in Together::labels(models) {
            let _ = writeln!(says, "  - \"{label}:{schema}\"");
        }
        says.push_str("imports:\n");
        for (place, model) in models.iter().enumerate() {
            let _ = writeln!(says, "  - \"m{place}:@{}\"", model.target.id);
        }
        says.push_str("elements: []\n");
        says
    }

    /// The labels these models write their schemas with, each with the schema it stands for. Where
    /// two models give one label to different schemas, the first model's stands.
    fn labels(models: &[&Listed]) -> BTreeMap<String, String> {
        let mut labels = BTreeMap::new();
        let parts = models.iter().flat_map(|model| &model.files);
        for part in parts.filter_map(|file| read_model(file).ok()) {
            for (label, schema) in part.schemas.iter().filter_map(|said| said.split_once(':')) {
                labels
                    .entry(label.to_string())
                    .or_insert_with(|| schema.to_string());
            }
        }
        labels
    }
}

/// One loaded library.
pub struct Kernel {
    directory: PathBuf,
    reading: Reading,
    standing: Standing,
    together: Together,
    /// Which of the program's loads this is.
    load: u64,
}

/// Counts the libraries this program has loaded, so that each load has a number of its own.
static LOADS: AtomicU64 = AtomicU64::new(0);

/// One state of a loaded library: which load it is, and how often Gulliver has rebuilt it since.
/// Two editions are the same only when no file has been read again between them. A library
/// loaded afresh is another edition even of the same folders, so a variant that gains or loses a
/// folder, and is loaded again for it, is seen to have changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Edition {
    load: u64,
    rebuilds: u64,
}

/// What became of one test when Gulliver ran it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum TestOutcome {
    /// It holds.
    Pass,
    /// It does not hold: the answer is not the one it expects.
    Fail,
    /// It could not be run: its query is wrong, or the target cannot be read.
    Error,
    /// It was not run, as the test itself says.
    Skip,
    /// It does not hold, as the test itself says it would not.
    Xfail,
    /// It holds, though the test says it would not.
    Xpass,
}

impl TestOutcome {
    /// Returns whether a test that came to this is unmet.
    pub fn is_unmet(self) -> bool {
        matches!(
            self,
            TestOutcome::Fail | TestOutcome::Error | TestOutcome::Xpass
        )
    }
}

/// One test of a test file, run.
#[derive(Debug, Clone, Deserialize)]
pub struct TestRun {
    /// The test's id, as its file gives it.
    pub id: String,
    /// What became of it.
    pub outcome: TestOutcome,
    /// What went wrong, or what was found in place of what was expected.
    #[serde(default)]
    pub detail: Option<String>,
}

/// Gulliver's report of a run of tests, as much of it as the bench reads.
#[derive(Deserialize)]
struct TestReport {
    suites: Vec<TestSuite>,
}

/// One test file of a report.
#[derive(Deserialize)]
struct TestSuite {
    tests: Vec<TestRun>,
}

/// Held while Gulliver's test runner has a library of the bench's: it finds its library in one
/// place for the whole program, so two runs must not be made at once.
static TESTING: Mutex<()> = Mutex::new(());

/// Runs one test file on a schema or a model, as Gulliver's `test` does, on the library found
/// from `directory` as `reading` says.
///
/// # Errors
///
/// [`Error::Project`] when Gulliver cannot read the library, the target or the test file.
pub fn test(
    directory: &Path,
    reading: &Reading,
    target: &Target,
    file: &Path,
) -> Result<Vec<TestRun>, Error> {
    let kernel = Kernel::open(directory, reading.clone())?;
    let options = TestOptions {
        tests: vec![file.display().to_string()],
        format: TestFormat::Yaml,
        ..Default::default()
    };
    let alone = TESTING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    standing::install(kernel.standing);
    let ran = testing::run_test_command(Path::new(&target.to_string()), &options);
    standing::uninstall();
    drop(alone);
    let _ = gulliver::diagnostic::take_warnings();
    let (report, _) = ran.map_err(problem)?;
    let report: TestReport = serde_saphyr::from_str(&report).map_err(|problem| {
        Error::Internal(format!(
            "Gulliver's report of its tests cannot be read: {problem}"
        ))
    })?;
    Ok(report
        .suites
        .into_iter()
        .flat_map(|suite| suite.tests)
        .collect())
}

/// Reads one model file as Gulliver does.
///
/// # Errors
///
/// [`Error::Project`] when the file cannot be read, and [`Error::Invalid`] when it is written in
/// Turtle, which the bench does not change.
pub fn read_model(path: &Path) -> Result<ModelPart, Error> {
    match files::parse_model_file(path).map_err(problem)? {
        ModelFile::Yaml(part) => Ok(*part),
        ModelFile::Turtle { .. } => Err(turtle(path)),
    }
}

/// Reads one schema file as Gulliver does.
///
/// # Errors
///
/// As [`read_model`].
pub fn read_schema(path: &Path) -> Result<SchemaPart, Error> {
    match files::parse_schema_file(path).map_err(problem)? {
        SchemaFile::Yaml(part) => Ok(*part),
        SchemaFile::Turtle { .. } => Err(turtle(path)),
    }
}

/// Makes the error for a file in Turtle where a change would need to add to it.
fn turtle(path: &Path) -> Error {
    Error::Invalid(format!(
        "{} is written in Turtle. The bench changes schemas and models written in YAML.",
        path.display()
    ))
}

/// Makes a part of a model that says nothing yet: the model's id, and the labels it writes with.
pub fn model_part(id: &str, schemas: Vec<String>, imports: Vec<String>) -> ModelPart {
    ModelPart {
        id: id.to_string(),
        namespace: String::new(),
        schemas,
        prefixes: BTreeMap::new(),
        default: String::new(),
        imports,
        import_prefixes: BTreeMap::new(),
        log: Vec::new(),
        retract: Vec::new(),
        unset: Vec::new(),
        unlink: Vec::new(),
        restore: Vec::new(),
        elements: Vec::new(),
        relationships: Vec::new(),
        links: Vec::new(),
    }
}

/// Makes a part of a schema that says nothing yet: the schema's id, and the labels it writes with.
pub fn schema_part(id: &str, imports: Vec<String>) -> SchemaPart {
    SchemaPart {
        id: id.to_string(),
        namespace: String::new(),
        imports,
        prefixes: BTreeMap::new(),
        default: String::new(),
        package: None,
        classes: Vec::new(),
        relationships: Vec::new(),
        enums: Vec::new(),
        retract: Vec::new(),
        unset: Vec::new(),
    }
}

/// Lists what a set of library entries selects, without a library file: every schema and model
/// with its files, and the files that could not be read. Relative entries are from `directory`.
///
/// # Errors
///
/// [`Error::Project`] when Gulliver cannot read what the entries select.
pub fn selected(directory: &Path, entries: &[String]) -> Result<Listing, Error> {
    let request = LibraryRequest {
        flags: entries.to_vec(),
        root_file: None,
        also: Vec::new(),
    };
    listing_of(&request, directory)
}

/// Lists what a request selects, as the bench reads a listing.
fn listing_of(request: &LibraryRequest, directory: &Path) -> Result<Listing, Error> {
    let listing = list(request, directory).map_err(problem)?;
    let entries = listing
        .ids
        .into_iter()
        .filter_map(|listed| {
            let kind = listed.kind.parse().ok()?;
            Some(Listed {
                target: Target {
                    kind,
                    id: listed.id,
                },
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

impl Kernel {
    /// Loads the library found from `directory` (its `gulliver.yaml`), as `reading` says.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when Gulliver cannot read the library.
    pub fn open(directory: &Path, reading: Reading) -> Result<Kernel, Error> {
        let mut standing = Standing::open_in(directory, &reading.instead).map_err(problem)?;
        if !reading.after.is_empty() {
            standing.add_entries(&reading.after).map_err(problem)?;
        }
        Ok(Kernel {
            directory: directory.to_path_buf(),
            reading,
            standing,
            together: Together::default(),
            load: LOADS.fetch_add(1, Ordering::Relaxed),
        })
    }

    /// Where this kernel keeps the model that is every model together.
    fn together_file(&self) -> PathBuf {
        let mut which = DefaultHasher::new();
        (&self.directory, &self.reading.instead, &self.reading.after).hash(&mut which);
        std::env::temp_dir()
            .join("gulliver-bench")
            .join(format!("{:016x}", which.finish()))
            .join(format!("{ALL_MODELS}.model.yaml"))
    }

    /// Sees that the model that is every model together says the models there now are, and that
    /// Gulliver has read it.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when its file cannot be written, or Gulliver cannot read the library
    /// with it.
    fn gather(&mut self) -> Result<(), Error> {
        let listing = self.listing()?;
        let models = || {
            listing
                .entries
                .iter()
                .filter(|entry| entry.target.kind == Kind::Model)
        };
        if models().any(|entry| entry.target.id == ALL_MODELS) {
            return Ok(());
        }
        let all: Vec<&Listed> = models().collect();
        let says = Together::of(&all);
        if says == self.together.says {
            return Ok(());
        }
        let file = self.together_file();
        let unwritten = |e: std::io::Error| {
            Error::Project(format!("{} cannot be written: {e}", file.display()))
        };
        if std::fs::read_to_string(&file).ok().as_ref() != Some(&says) {
            std::fs::create_dir_all(file.parent().unwrap_or(&file)).map_err(unwritten)?;
            std::fs::write(&file, &says).map_err(unwritten)?;
        }
        if self.together.says.is_empty() {
            let entry = file.display().to_string();
            self.standing.add_entries(&[entry]).map_err(problem)?;
        } else {
            self.standing.refresh().map_err(problem)?;
        }
        self.together.says = says;
        Ok(())
    }

    /// Returns the folder the library file lies in, where Gulliver was opened.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns which library this is.
    pub fn reading(&self) -> &Reading {
        &self.reading
    }

    /// Returns every file the library selects, in the order Gulliver reads them.
    pub fn files(&self) -> Vec<PathBuf> {
        let together = self.together_file();
        let mut files = self.standing.files();
        files.retain(|file| *file != together);
        files
    }

    /// Checks a schema or a model as Gulliver's `check` does, and returns what it found wrong, a
    /// line each. Nothing wrong is an empty list.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the target is not on the library.
    pub fn check(&mut self, target: &Target) -> Result<Vec<String>, Error> {
        let workspace = self.workspace_with(target)?;
        let found = match target.kind {
            Kind::Schema => workspace.check_schema_id(&target.id).map(drop),
            Kind::Model => workspace.check_model_id(&target.id, &[]).map(drop),
        };
        let _ = gulliver::diagnostic::take_warnings();
        let lines = |document: DiagnosticDocument| {
            document
                .diagnostics
                .into_iter()
                .map(|diagnostic| diagnostic.message.trim_end().to_string())
                .collect()
        };
        Ok(found.err().map(lines).unwrap_or_default())
    }

    /// Looks at the files again and rebuilds if any changed. The answer is the edition the
    /// library is now in, which is another whenever the library has changed.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when Gulliver cannot read the library's files.
    pub fn refresh(&mut self) -> Result<Edition, Error> {
        self.standing.refresh().map_err(problem)?;
        Ok(Edition {
            load: self.load,
            rebuilds: self.standing.generation(),
        })
    }

    /// Lists what is on the library: every schema and model with its files, and the files that
    /// could not be read. Gulliver lists viewpoints too: [`Kernel::viewpoints`] says which apply.
    pub fn listing(&self) -> Result<Listing, Error> {
        let request = LibraryRequest {
            flags: self.reading.instead.clone(),
            root_file: None,
            also: self.reading.after.clone(),
        };
        listing_of(&request, &self.directory)
    }

    /// Returns Gulliver's workspace, once it is known to hold the schema or model asked about.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when no file on the library declares the id, and [`Error::Project`]
    /// when Gulliver cannot read the library.
    fn workspace_with(&mut self, target: &Target) -> Result<&mut Workspace, Error> {
        if target.is_all_models() {
            self.gather()?;
        }
        let workspace = self.standing.workspace().map_err(problem)?;
        let Target { kind, id } = target;
        if workspace.part_paths(gulliver_kind(*kind), id).is_empty() {
            return Err(Error::NotFound(format!(
                "there is no {kind} named `{id}` on the library. `library` lists what is."
            )));
        }
        Ok(workspace)
    }

    /// Runs a query over a schema or a model: a SELECT or an ASK.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the target is not on the library, and [`Error::Invalid`] when
    /// Gulliver cannot run the query, with what it says of it.
    pub fn query(&mut self, target: &Target, sparql: &str) -> Result<Queried, Error> {
        let request = QueryRequest {
            sparql: sparql.to_string(),
            own: false,
            edges: false,
            // The query is written with the target's own labels.
            prefixes: None,
        };
        let workspace = self.workspace_with(target)?;
        let answer = workspace.query_id(gulliver_kind(target.kind), &target.id, &[], &request);
        // Gulliver keeps warnings for its command line to print; a linked program has to take them
        // or they pile up.
        let _ = gulliver::diagnostic::take_warnings();
        let answer = answer.map_err(|document| match problem(document) {
            Error::Project(said) => Error::Invalid(said),
            other => other,
        })?;
        let answered = match answer.outcome {
            QueryOutcome::Rows { variables, rows } => {
                let text = |cell: Option<Cell>| cell.as_ref().map(Cell::text);
                let row = |row: Vec<Option<Cell>>| row.into_iter().map(text).collect();
                Answered::Rows {
                    variables,
                    rows: rows.into_iter().map(row).collect(),
                }
            }
            QueryOutcome::Boolean(holds) => Answered::Holds(holds),
        };
        Ok(Queried {
            answered,
            warnings: answer.warnings,
        })
    }

    /// Runs a SELECT over a schema or a model.
    pub fn select(&mut self, target: &Target, sparql: &str) -> Result<Table, Error> {
        match self.query(target, sparql) {
            Ok(Queried {
                answered: Answered::Rows { rows, .. },
                ..
            }) => Ok(Table { rows }),
            Ok(_) => Err(Error::Internal(
                "the query is an ASK; a SELECT is needed here".into(),
            )),
            // A query the bench wrote itself is the bench's to get right; what stops it is the
            // project's files.
            Err(Error::Invalid(said)) => Err(Error::Project(said)),
            Err(other) => Err(other),
        }
    }

    /// A schema or a model as Gulliver's own `view` gives it: everything it holds and what it
    /// imports, less what it retracts.
    pub fn view(&mut self, target: &Target) -> Result<Seen, Error> {
        self.seen(target, None)
    }

    /// A schema or a model as one of Gulliver's viewpoints keeps it: the things of the classes
    /// and packages the viewpoint names, and the kinds of link it names between them.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the target is not on the library, or no viewpoint of that id
    /// applies to it, with those that do.
    pub fn through(&mut self, target: &Target, viewpoint: &str) -> Result<Seen, Error> {
        let applying = self.viewpoints(target)?;
        if !applying.iter().any(|known| known.id == viewpoint) {
            let ids: Vec<&str> = applying.iter().map(|known| known.id.as_str()).collect();
            let known = match ids.as_slice() {
                [] => "No viewpoint on the library applies to it.".to_string(),
                ids => format!("Those that do: {}.", ids.join(", ")),
            };
            return Err(Error::NotFound(format!(
                "no viewpoint called `{viewpoint}` applies to {target}. {known}"
            )));
        }
        self.seen(target, Some(viewpoint))
    }

    /// Lists Gulliver's viewpoints that apply to a schema or a model, with how much of it each
    /// keeps.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when the target is not on the library.
    pub fn viewpoints(&mut self, target: &Target) -> Result<Vec<SeenViewpoint>, Error> {
        let workspace = self.workspace_with(target)?;
        let applying = match target.kind {
            Kind::Schema => workspace.applicable_viewpoints_of_schema(&target.id),
            Kind::Model => workspace.applicable_viewpoints(&target.id, &[]),
        };
        let _ = gulliver::diagnostic::take_warnings();
        let seen = |viewpoint: ApplicableViewpoint| SeenViewpoint {
            id: viewpoint.id,
            title: viewpoint.title,
            about: viewpoint.description,
            things: viewpoint.nodes,
            links: viewpoint.edges,
        };
        Ok(applying.map_err(problem)?.into_iter().map(seen).collect())
    }

    /// A schema or a model as Gulliver's `view` gives it, whole or through a viewpoint.
    fn seen(&mut self, target: &Target, viewpoint: Option<&str>) -> Result<Seen, Error> {
        let workspace = self.workspace_with(target)?;
        let id = &target.id;
        let drawn = match target.kind {
            Kind::Schema => workspace.view_schema_id(id, false, RawSelection::default(), viewpoint),
            Kind::Model => {
                let every_property = RawSelection {
                    all_properties: true,
                    ..Default::default()
                };
                workspace.view_model_id(id, &[], false, every_property, viewpoint)
            }
        };
        let _ = gulliver::diagnostic::take_warnings();
        let drawn = drawn.map_err(problem)?;
        let things = drawn.nodes.into_iter().map(|node| SeenThing {
            id: node.id,
            kind: node.type_iri,
            label: node.label,
            details: node.details,
        });
        let links = drawn.edges.into_iter().map(|edge| SeenLink {
            from: edge.source,
            to: edge.target,
            name: edge.type_iri,
        });
        Ok(Seen::in_order(things.collect(), links.collect()))
    }

    /// The files that make up a schema or a model, in the order Gulliver numbers them: a query's
    /// `GRAPH ?g` names a part as `gulliver:model/<id>/<number>`, and the number is a place in this
    /// list.
    pub fn parts(&mut self, target: &Target) -> Result<Vec<PathBuf>, Error> {
        let workspace = self.workspace_with(target)?;
        Ok(workspace.part_paths(gulliver_kind(target.kind), &target.id))
    }
}
