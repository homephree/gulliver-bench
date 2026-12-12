//! The one table of commands (DESIGN.md §8, rule 1). The window, `gulliver-bench call` and the
//! agent's face all come through [`call`], with who is asking, a [`Command`] and its arguments as
//! JSON, and get JSON back. Nothing can be done one way and not another.
//!
//! The person is an argument of every call (rule 2). No command works out who is asking from the
//! machine.
//!
//! [`Command`] names every command. What each is for, what it takes and what runs it are matched on
//! it, so a command cannot be added without saying all three. A way in is handed a name as text;
//! it reads the name once and passes the `Command` on:
//!
//! ```
//! use bench_core::{Command, Error};
//!
//! assert_eq!("contents".parse(), Ok(Command::Contents));
//! assert_eq!(Command::Contents.to_string(), "contents");
//! assert!(matches!("nonsense".parse::<Command>(), Err(Error::NoSuchCommand { .. })));
//! ```
//!
//! What a command takes is a struct of its own too, which reads itself from the call's JSON and
//! refuses what it does not know. Its schema is what `commands` lists and what an agent is told
//! each tool takes, so the words beside an argument are the comment on its field.
//!
//! A command's answer is a struct of its own, written beside the function that makes it. The table
//! turns it into JSON, which is what every way in speaks, and the page's types are generated from
//! the same structs (`tools/page-types.sh`).

use crate::ask;
use crate::compare::{self, Comparison, Said, Side};
use crate::kernel::{Edition, Kernel, Reading};
use crate::library::{OfLibrary, OfTarget};
use crate::project::{self, Project};
use crate::variant::{self, Folders, Variant};
use crate::{
    Error, adopt, change, check, compact, digest, files, find, guide, library, offers, query,
    saved, setup, share, skills, texts, thing, views,
};
use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use schemars::{JsonSchema, Schema};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use strum::{Display, EnumMessage, EnumString, VariantArray};
use ts_rs::TS;

/// What the bench thread owns: the open project, and every library Gulliver has loaded for it:
/// common's, and one for each variant a person has looked at.
pub struct Desk {
    /// The open project.
    pub project: Project,
    common: Kernel,
    /// The variants that are loaded, each by whose reading of it and its name.
    variants: HashMap<(String, String), Kernel>,
    /// What has been asked for in words, and how each request is going.
    requests: ask::Requests,
}

impl Desk {
    /// Opens a project and loads its library.
    ///
    /// # Errors
    ///
    /// As [`Project::read`], and [`Error::Project`] when Gulliver cannot read the library.
    pub fn open(project_file: &Path) -> Result<Desk, Error> {
        let project = Project::read(project_file)?;
        let common = Kernel::open(&library_directory(&project), Reading::default())?;
        Ok(Desk {
            project,
            common,
            variants: HashMap::new(),
            requests: ask::Requests::default(),
        })
    }

    /// Returns the library as one person reads one version of it: common, or a variant, which is
    /// common with the variant's folders read after it. A variant is loaded when it is first asked
    /// for, and again when its folders are not the ones it was loaded from.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such variant, and [`Error::Project`] when Gulliver
    /// cannot read it.
    pub fn reading(
        &mut self,
        person: &str,
        variant: &Variant,
    ) -> Result<(&Project, &mut Kernel), Error> {
        let Variant::Named(name) = variant else {
            return Ok((&self.project, &mut self.common));
        };
        let folders = Folders::of(&self.project, person, name);
        if !folders.exist() {
            return Err(Error::NotFound(format!(
                "there is no variant named `{name}`. `variants` lists them."
            )));
        }
        let (key, reading) = ((person.to_string(), name.clone()), folders.reading());
        let directory = library_directory(&self.project);
        let kernel = match self.variants.entry(key) {
            Entry::Occupied(held) if held.get().reading() == &reading => held.into_mut(),
            Entry::Occupied(mut held) => {
                held.insert(Kernel::open(&directory, reading)?);
                held.into_mut()
            }
            Entry::Vacant(space) => space.insert(Kernel::open(&directory, reading)?),
        };
        kernel.refresh()?;
        Ok((&self.project, kernel))
    }

    /// Sets one schema or model as the version `from` reads it beside how the version `to`
    /// does. A version is the same as itself, and nothing is read to say so.
    ///
    /// # Errors
    ///
    /// As [`Desk::reading`], and [`Error::NotFound`] when `to` has no such target.
    pub fn compared(
        &mut self,
        person: &str,
        (from, to): (&Variant, &Variant),
        target: &library::Target,
    ) -> Result<Comparison, Error> {
        if from == to {
            return Ok(Comparison::default());
        }
        // A target only `to` has says nothing in `from`, and all of it is then added.
        let (_, kernel) = self.reading(person, from)?;
        let before = Said::of(kernel, target).unwrap_or_default();
        let (_, kernel) = self.reading(person, to)?;
        Ok(Comparison::between(&before, &Said::of(kernel, target)?))
    }
}

/// What `open` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Open {
    /// The project file, or the folder it is in, in full.
    pub project: String,
}

/// Returns the open project, for a command that is about one.
fn opened(held: &mut Option<Desk>) -> Result<&mut Desk, Error> {
    held.as_mut().ok_or(Error::NoProject)
}

/// Returns the folder Gulliver's library file lies in, which is where Gulliver is opened.
pub(crate) fn library_directory(project: &Project) -> PathBuf {
    let beside = project.library.parent().unwrap_or(&project.directory);
    beside.to_path_buf()
}

/// A JSON object: names and their values.
pub type JsonObject = serde_json::Map<String, Value>;

/// One argument a command takes, as `commands` lists it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Argument {
    /// The argument's name.
    pub name: String,
    /// Whether the command cannot be called without it.
    pub needed: bool,
    /// What it is and what it may be, in a sentence or two.
    pub about: String,
}

/// What a command takes when it takes nothing.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Nothing {}

/// A command of the bench. Its name, in a call and in an answer alike, is this in lower case.
/// What is written of each here is what the bench says the command is for: `commands`, `help`
/// and the agent's tools all give it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, Display, EnumString, VariantArray, EnumMessage,
)]
#[serde(rename_all = "kebab-case")]
#[strum(
    serialize_all = "kebab-case",
    parse_err_ty = Error,
    parse_err_fn = no_such_command
)]
#[ts(export_to = "answers.ts", rename_all = "kebab-case")]
pub enum Command {
    /// The open project: its title, what it is about, where its files are, and whose changes these
    /// are.
    Project,
    /// Opens another project in place of the open one: a project file, or the folder it is in.
    Open,
    /// Looks at a folder to see what a project could be made of: the schemas and models in it, the
    /// library entries that would select them, and what they need that is not there. It writes
    /// nothing.
    Survey,
    /// Makes a folder into a project and opens it: writes its project file, and its library file
    /// where it has none. Nothing that is there already is changed.
    NewProject,
    /// What is on the library: every schema and model with the files that make it up, common's
    /// tests, and any file that could not be read.
    Library,
    /// One schema's classes, or one model's elements, grouped by package.
    Contents,
    /// The views there are of a schema or a model: what each shows, and what a person can set about
    /// it.
    Views,
    /// One view of a schema or a model: words, tables, a picture (SVG, laid out) with what its
    /// colours mean, or, for the matrix, a grid. A picture too large to read is drawn folded, or
    /// listed as tables. With `select`, a view of only the things a form, a query or a viewpoint
    /// keeps.
    View,
    /// One class or element: what it is, its properties with the file that says each, its links out
    /// and in, and what became of it since another version.
    Thing,
    /// What a selection of a schema or a model can name: its classes and packages, the links its
    /// things have, and Gulliver's viewpoints that apply. What `view` takes as `select` is made
    /// from these.
    Selectable,
    /// Finds classes and elements anywhere on the library by part of a name or an id.
    Find,
    /// Shows a file of the project in the computer's own file manager, on the machine the bench is
    /// running on.
    Reveal,
    /// Common and every variant the person can read: the shared ones and their own, with what each
    /// is for.
    Variants,
    /// Makes a new variant of the person's own, to put changes in. Nobody else sees it until it is
    /// shared.
    NewVariant,
    /// Makes one change to a schema or a model: one operation, written as the next file of the
    /// person's own changes to the variant, and checked. Common is never written.
    Change,
    /// A variant's changes, newest first: who made each, when and what it did, with what Gulliver's
    /// check finds wrong.
    Changes,
    /// Takes back the person's last change to a variant, by removing its file.
    Undo,
    /// Shares the person's changes to a variant: moves them to where everyone on the project reads
    /// them. What that would overrule that someone else put there is listed first, and nothing is
    /// written over it unless the call says so.
    Share,
    /// Compacts a variant: replaces its change files with the fewest that say the same, one for
    /// each schema or model and package. The old files and the new are read and compared first, and
    /// nothing is replaced unless they say the same.
    Compact,
    /// Adopts a shared variant: folds it into common's own files, so that common says what the
    /// variant said, and takes the variant away. Common's tests are run on the variant first, and
    /// what would be written is proved to say the same. An id it gives a new element that another
    /// variant gives one too stops it, unless the call says `clash: adopt`. Nothing is written
    /// unless the call says `write: yes`.
    Adopt,
    /// The texts of a version: Markdown files that point at the model. Each says whose it is, how
    /// it differs from common's, and how many of its links point at nothing.
    Texts,
    /// Starts a text from a view: the view's words as Markdown, or its picture, in a file among
    /// your own changes to the variant. It does not write over a text.
    NewText,
    /// One text: its Markdown as it is written, the same as HTML with its links to things and its
    /// pictures found, and every link and picture that points at nothing, with its line.
    ReadText,
    /// Writes a text of your own: the whole file, as given, among your own changes to the variant.
    /// Answers the text as `read-text` does, with what its links point at.
    WriteText,
    /// The saved views of a version: each a view of a chosen part of a schema or model, kept under
    /// a name. Each says whose it is, what it is of, what `view` is to be asked to show it, and
    /// what is wrong with it.
    SavedViews,
    /// Keeps a view under a name, among your own changes to the variant: what it is of, which
    /// things it keeps, the view it opens in and what was set. Its selection is run first. A view
    /// of your own of that name is written over.
    SaveView,
    /// Takes away a saved view of your own. One that is the shared variant's or common's is left.
    RemoveView,
    /// Asks for a view in words. The bench runs Claude Code, which this machine must have, to find
    /// the filter that says it and keep it as a saved view of your own. It answers at once with
    /// the request's number, or when the agent has finished if `wait` says so.
    Ask,
    /// How a request made with `ask` is going: still asking, answered with what was kept, or
    /// failed and why.
    Asked,
    /// How two versions differ, common or any variant with any other: every class and element
    /// added, removed or changed, with what changed in each, and what the check finds wrong in one
    /// and not in the other. `view` with `against` draws the same on a picture.
    Compare,
    /// What Gulliver's check finds wrong in a version: in one schema or model, or in all of them,
    /// with the links in its texts that point at nothing.
    Check,
    /// Asks a schema or a model a question in SPARQL: a SELECT's rows, or an ASK's answer. Nothing
    /// is written. The skill `querying` says how the data is shaped.
    Query,
    /// A schema said whole, in Markdown: every package, every class with what it is for, every
    /// property with what it holds. Read it before writing a model.
    Digest,
    /// One file as text: any file in the project's folder, or of its library, but not another
    /// person's unshared changes.
    ReadFile,
    /// Writes one file, whole, inside a variant of your own changes, and answers with what the
    /// variant's check finds now. Anywhere else is refused.
    WriteFile,
    /// What can be added or set: the classes there are to choose from, the properties the selected
    /// thing may be given, and what was removed and can be put back.
    Offers,
    /// Proposes an id for a new element of a model, or for one to be renamed: how the model's
    /// elements of that class begin theirs, then the name, and free in every variant you can read.
    SuggestId,
    /// Looks at the library's files again. Its answer changes when any of them has: how the window
    /// knows to redraw.
    Stamp,
    /// The guide: its topics, or one topic's text.
    Guide,
    /// The skills, or one skill's method: how to work in a variant, query, read a check and change
    /// a schema.
    Skill,
    /// This table: every command, what it is for and what it takes.
    Commands,
}

/// Makes the error for a name that is no command's.
fn no_such_command(name: &str) -> Error {
    Error::NoSuchCommand {
        name: name.to_string(),
    }
}

/// One row of the table, as `commands` answers it: a command, what it is for and what it takes.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct CommandSummary {
    /// The command.
    pub name: Command,
    /// What the command is for, as a sentence.
    pub about: String,
    /// The arguments it takes.
    pub takes: Vec<Argument>,
    /// How far it reaches: an agent is offered only what stays within the open project.
    pub reach: Reach,
}

/// How far a command reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Reach {
    /// It reads and writes within the open project, and what its library reads.
    Project,
    /// It reaches anywhere on the computer the bench runs on: another folder, another project,
    /// the computer's own file manager. That is right for a person at their own computer, and
    /// is not offered to an agent.
    Machine,
}

/// What `stamp` answers.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Stamp {
    /// A number that changes whenever a file of the library has, or a text or a saved view of
    /// the version.
    pub stamp: u64,
}

impl Stamp {
    /// Makes one number of the things that change: the edition of the library, and the
    /// fingerprints of the version's texts and saved views. It is kept small enough for a page to
    /// hold whole.
    fn of(library: Edition, carried: (u64, u64)) -> Stamp {
        let mut hasher = DefaultHasher::new();
        (library, carried).hash(&mut hasher);
        Stamp {
            stamp: hasher.finish() >> 11,
        }
    }
}

impl Command {
    /// Every command, in the order they are listed in.
    pub const ALL: &'static [Command] = <Command as VariantArray>::VARIANTS;

    /// Returns what the command is for, as a sentence or a few: what its documentation says.
    pub fn about(self) -> String {
        let said = self.get_documentation().unwrap_or_default();
        said.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Returns the JSON Schema of what the command takes: an object, each argument a property
    /// described by the comment on its field.
    pub fn schema(self) -> JsonObject {
        match self {
            Command::Project | Command::Variants | Command::Commands => schema_of::<Nothing>(),
            Command::Library | Command::Stamp => schema_of::<OfLibrary>(),
            Command::Open => schema_of::<Open>(),
            Command::Survey => schema_of::<setup::Look>(),
            Command::NewProject => schema_of::<setup::New>(),
            Command::Find => schema_of::<find::Ask>(),
            Command::Reveal => schema_of::<project::Reveal>(),
            Command::NewVariant => schema_of::<variant::New>(),
            Command::Change => schema_of::<change::Ask>(),
            Command::Offers => schema_of::<offers::Ask>(),
            Command::SuggestId => schema_of::<change::ids::Ask>(),
            Command::Share => schema_of::<share::Ask>(),
            Command::Compact => schema_of::<compact::Ask>(),
            Command::Adopt => schema_of::<adopt::Ask>(),
            Command::Texts => schema_of::<texts::OfVariant>(),
            Command::ReadText => schema_of::<texts::OfText>(),
            Command::NewText => schema_of::<texts::New>(),
            Command::WriteText => schema_of::<texts::Write>(),
            Command::SavedViews => schema_of::<saved::OfVariant>(),
            Command::SaveView => schema_of::<saved::Save>(),
            Command::Ask => schema_of::<ask::Ask>(),
            Command::Asked => schema_of::<ask::Which>(),
            Command::RemoveView => schema_of::<saved::Remove>(),
            Command::Compare => schema_of::<compare::Ask>(),
            Command::Changes | Command::Undo => schema_of::<change::OfVariant>(),
            Command::Contents | Command::Views | Command::Selectable => schema_of::<OfTarget>(),
            Command::View => schema_of::<views::Ask>(),
            Command::Thing => schema_of::<thing::Ask>(),
            Command::Guide => schema_of::<guide::Ask>(),
            Command::Check => schema_of::<check::Ask>(),
            Command::Query => schema_of::<query::Ask>(),
            Command::Digest => schema_of::<digest::Ask>(),
            Command::ReadFile => schema_of::<files::Read>(),
            Command::WriteFile => schema_of::<files::Write>(),
            Command::Skill => schema_of::<skills::Ask>(),
        }
    }

    /// Returns the arguments the command takes, read from its schema.
    pub fn takes(self) -> Vec<Argument> {
        let schema = self.schema();
        let needed: Vec<&str> = schema
            .get("required")
            .and_then(Value::as_array)
            .map(|names| names.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let properties = schema.get("properties").and_then(Value::as_object);
        let argument = |(name, property): (&String, &Value)| Argument {
            name: name.clone(),
            needed: needed.contains(&name.as_str()),
            about: property["description"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        };
        properties.into_iter().flatten().map(argument).collect()
    }

    /// Returns how far the command reaches.
    pub fn reach(self) -> Reach {
        match self {
            Command::Open
            | Command::Survey
            | Command::NewProject
            | Command::Reveal
            | Command::Ask
            | Command::Asked => Reach::Machine,
            _ => Reach::Project,
        }
    }

    /// Whether the command is about the open project, and so cannot be run with none open.
    pub fn needs_project(self) -> bool {
        !matches!(
            self,
            Command::Open | Command::Survey | Command::NewProject | Command::Commands
        )
    }

    /// Runs the command for one person, and gives its answer as JSON. `held` is the open project,
    /// if there is one; `open` and `new-project` put another in its place.
    fn run(self, held: &mut Option<Desk>, person: &str, arguments: &Value) -> Result<Value, Error> {
        use Command as C;
        match self {
            C::Open => json(open(held, person, &self.read(arguments)?)),
            C::NewProject => json(new_project(held, person, &self.read(arguments)?)),
            C::Survey => json(setup::survey(&self.read(arguments)?)),
            C::Commands => {
                let Nothing {} = self.read(arguments)?;
                json(Ok(table()))
            }
            C::Project => {
                let Nothing {} = self.read(arguments)?;
                json(Ok(opened(held)?.project.summary(person)))
            }
            C::Variants => {
                let Nothing {} = self.read(arguments)?;
                json(Ok(variant::list(&opened(held)?.project, person)))
            }
            C::Library => json(listed_library(
                opened(held)?,
                person,
                &self.read(arguments)?,
            )),
            C::Contents => json(contents(opened(held)?, person, &self.read(arguments)?)),
            C::Views => {
                let OfTarget { target, .. } = self.read(arguments)?;
                opened(held)?;
                json(Ok(views::catalogue(&target)))
            }
            C::View => {
                let desk = opened(held)?;
                let ask = view_asked(desk, person, arguments)?;
                json(shown(desk, person, &ask))
            }
            C::Thing => json(thing(opened(held)?, person, &self.read(arguments)?)),
            C::Selectable => {
                let OfTarget { target, variant } = self.read(arguments)?;
                let (_, kernel) = opened(held)?.reading(person, &variant)?;
                json(views::selectable(kernel, &target))
            }
            C::Find => {
                let ask: find::Ask = self.read(arguments)?;
                let (_, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(find::find(kernel, &ask))
            }
            C::Reveal => json(project::reveal(
                &opened(held)?.project,
                &self.read(arguments)?,
            )),
            C::NewVariant => json(variant::new(
                &opened(held)?.project,
                person,
                &self.read(arguments)?,
            )),
            C::Change => json(change::change(
                opened(held)?,
                person,
                &self.read(arguments)?,
            )),
            C::Changes => json(change::changes(
                opened(held)?,
                person,
                &self.read(arguments)?,
            )),
            C::Undo => json(change::undo(
                &opened(held)?.project,
                person,
                &self.read(arguments)?,
            )),
            C::Share => json(share::share(opened(held)?, person, &self.read(arguments)?)),
            C::Compact => json(compact::compact(
                &opened(held)?.project,
                person,
                &self.read(arguments)?,
            )),
            C::Adopt => json(adopt::adopt(
                &opened(held)?.project,
                person,
                &self.read(arguments)?,
            )),
            C::Texts => {
                let ask: texts::OfVariant = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(texts::texts(project, kernel, person, &ask.variant))
            }
            C::ReadText => {
                let ask: texts::OfText = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(texts::read(project, kernel, person, &ask))
            }
            C::NewText => json(texts::new(opened(held)?, person, &self.read(arguments)?)),
            C::WriteText => json(texts::write(opened(held)?, person, &self.read(arguments)?)),
            C::SavedViews => {
                let ask: saved::OfVariant = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(Ok(saved::saved_views(
                    project,
                    kernel,
                    person,
                    &ask.variant,
                )))
            }
            C::SaveView => json(saved::save(opened(held)?, person, &self.read(arguments)?)),
            C::RemoveView => json(saved::remove(
                &opened(held)?.project,
                person,
                &self.read(arguments)?,
            )),
            C::Ask => {
                let desk = opened(held)?;
                let ask: ask::Ask = self.read(arguments)?;
                desk.reading(person, &ask.variant)?;
                json(desk.requests.ask(&desk.project, person, &ask))
            }
            C::Asked => json(opened(held)?.requests.asked(self.read(arguments)?)),
            C::Compare => json(compared(opened(held)?, person, &self.read(arguments)?)),
            C::Offers => {
                let ask: offers::Ask = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(offers::offers(project, kernel, &ask))
            }
            C::SuggestId => {
                let ask: change::ids::Ask = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(change::ids::suggest(project, person, kernel, &ask))
            }
            C::Stamp => json(stamp(opened(held)?, person, &self.read(arguments)?)),
            C::Guide => match self.read(arguments)? {
                guide::Ask { topic: Some(name) } => {
                    json(guide::topic(&opened(held)?.project, &name))
                }
                guide::Ask { topic: None } => json(Ok(guide::topics(&opened(held)?.project))),
            },
            C::Check => {
                let ask: check::Ask = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(check::checked(project, kernel, person, &ask))
            }
            C::Query => {
                let ask: query::Ask = self.read(arguments)?;
                let (_, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(query::query(kernel, &ask))
            }
            C::Digest => {
                let ask: digest::Ask = self.read(arguments)?;
                let (project, kernel) = opened(held)?.reading(person, &ask.variant)?;
                json(digest::digest(project, kernel, &ask))
            }
            C::ReadFile => json(files::read(opened(held)?, person, &self.read(arguments)?)),
            C::WriteFile => json(files::write(opened(held)?, person, &self.read(arguments)?)),
            C::Skill => match self.read(arguments)? {
                skills::Ask { name: Some(name) } => {
                    json(skills::skill(&opened(held)?.project, &name))
                }
                skills::Ask { name: None } => json(Ok(skills::skills(&opened(held)?.project))),
            },
        }
    }

    /// Returns the command's row of the table: its name, what it is for and what it takes.
    pub fn summary(self) -> CommandSummary {
        CommandSummary {
            name: self,
            about: self.about(),
            takes: self.takes(),
            reach: self.reach(),
        }
    }

    /// Describes the command in full: what it does, each argument, and a line to copy.
    pub fn usage(self) -> String {
        let takes = self.takes();
        let mut out = format!("{self}\n  {}\n", self.about());
        if takes.is_empty() {
            out.push_str("\n  It takes no arguments.\n");
        }
        for argument in &takes {
            let needed = if argument.needed { "  (needed)" } else { "" };
            out.push_str(&format!(
                "\n  {}{needed}\n      {}\n",
                argument.name, argument.about
            ));
        }
        let example: Vec<String> = takes
            .iter()
            .filter(|argument| argument.needed)
            .map(|argument| format!("\"{}\": \"…\"", argument.name))
            .collect();
        let arguments = if example.is_empty() {
            String::new()
        } else {
            format!(" '{{{}}}'", example.join(", "))
        };
        out.push_str(&format!(
            "\n  gulliver-bench call {self}{arguments} --project bench.yaml\n"
        ));
        out
    }

    /// Reads what the command takes from a call's arguments: a JSON object, or nothing at all
    /// where every argument can be left out.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when an argument is missing, is not one the command has, or is not what
    /// it should be. The error says which, and then how the command is used.
    fn read<A: DeserializeOwned>(self, arguments: &Value) -> Result<A, Error> {
        let given = match arguments {
            Value::Null => Value::Object(serde_json::Map::new()),
            Value::Object(_) => arguments.clone(),
            _ => return Err(self.misused("its arguments are an object of names and values")),
        };
        serde_json::from_value(given).map_err(|problem| self.misused(&problem.to_string()))
    }

    /// Makes the error for a command called wrongly: what is wrong, then how the command is used.
    fn misused(self, wrong: &str) -> Error {
        let wrong = wrong.trim_end_matches('.');
        Error::Invalid(format!(
            "{self} cannot be called that way: {wrong}.\n\n{}",
            self.usage()
        ))
    }
}

/// Writes the JSON Schema of a command's arguments, with every type written out where it is used:
/// a tool's schema stands alone.
fn schema_of<A: JsonSchema>() -> JsonObject {
    let mut settings = SchemaSettings::draft2020_12().with_transform(RecursiveTransform(unwrapped));
    settings.inline_subschemas = true;
    let mut schema = settings.into_generator().into_root_schema_for::<A>();
    std::mem::take(schema.ensure_object())
}

/// Takes the line ends out of a schema's description. The description is a comment in the code,
/// wrapped to fit the code's width, and where its lines end is no part of what it says.
fn unwrapped(schema: &mut Schema) {
    if let Some(Value::String(description)) = schema.get_mut("description") {
        *description = description.replace('\n', " ");
    }
}

/// Answers `open`: puts another project in place of the open one.
fn open(
    held: &mut Option<Desk>,
    person: &str,
    ask: &Open,
) -> Result<project::ProjectSummary, Error> {
    let desk = Desk::open(Path::new(ask.project.trim()))?;
    let summary = desk.project.summary(person);
    *held = Some(desk);
    Ok(summary)
}

/// Answers `new-project`: makes a folder into a project, and puts it in place of the open one.
fn new_project(
    held: &mut Option<Desk>,
    person: &str,
    ask: &setup::New,
) -> Result<setup::Made, Error> {
    let (desk, made) = setup::new_project(person, ask)?;
    *held = Some(desk);
    Ok(made)
}

/// Answers `library`.
fn listed_library(
    desk: &mut Desk,
    person: &str,
    ask: &OfLibrary,
) -> Result<library::Library, Error> {
    let (project, kernel) = desk.reading(person, &ask.variant)?;
    library::listed(project, kernel)
}

/// Answers `contents`: what a schema or model holds, each thing with what became of it since
/// common.
fn contents(desk: &mut Desk, person: &str, ask: &OfTarget) -> Result<library::Contents, Error> {
    let since_common = (&Variant::Common, &ask.variant);
    let comparison = desk.compared(person, since_common, &ask.target)?;
    let (_, kernel) = desk.reading(person, &ask.variant)?;
    let contents = library::contents(kernel, &ask.target)?;
    Ok(contents.compared(&comparison))
}

/// Reads what `view` is asked. With `saved`, it is what the saved view asks, with whatever else
/// the call says standing in place of it.
fn view_asked(desk: &Desk, person: &str, arguments: &Value) -> Result<views::Ask, Error> {
    let filled = saved::filled(&desk.project, person, arguments)?;
    Command::View.read(&filled)
}

/// Answers `view`, as what it is before it is written as JSON: a picture, a grid, words or
/// tables.
fn shown(desk: &mut Desk, person: &str, ask: &views::Ask) -> Result<views::Shown, Error> {
    let beside = match ask.set_beside()? {
        Some(beside) => {
            let (project, kernel) = desk.reading(person, &beside.0)?;
            Some(views::Beside::read(project, kernel, ask, beside)?)
        }
        None => None,
    };
    let (project, kernel) = desk.reading(person, &ask.variant)?;
    views::view(project, kernel, ask, beside)
}

/// Answers `thing`: the thing, the texts that mention it, and what became of it since the
/// version it is set beside.
fn thing(desk: &mut Desk, person: &str, ask: &thing::Ask) -> Result<thing::ThingDetails, Error> {
    let (project, kernel) = desk.reading(person, &ask.variant)?;
    let mut details = thing::thing(project, kernel, ask)?;
    details.mentioned = texts::mentions(project, kernel, person, &ask.variant, &details.id)?;
    let Some(against) = ask.set_beside() else {
        return Ok(details);
    };
    let comparison = desk.compared(person, (&against, &ask.variant), &ask.target)?;
    Ok(details.compared(against, &comparison))
}

/// Answers `compare`: reads both versions, and says how they differ.
fn compared(desk: &mut Desk, person: &str, ask: &compare::Ask) -> Result<compare::Compared, Error> {
    let (_, from) = desk.reading(person, &ask.from)?;
    let from = Side::read(from, ask.target.as_ref())?;
    let (_, to) = desk.reading(person, &ask.to)?;
    let to = Side::read(to, ask.target.as_ref())?;
    Ok(compare::between(ask, &from, &to))
}

/// Answers `stamp`: looks at the library's files again, and at the version's texts and saved
/// views.
fn stamp(desk: &mut Desk, person: &str, ask: &OfLibrary) -> Result<Stamp, Error> {
    let (project, kernel) = desk.reading(person, &ask.variant)?;
    let texts = texts::fingerprint(project, person, &ask.variant);
    let views = saved::fingerprint(project, person, &ask.variant);
    Ok(Stamp::of(kernel.refresh()?, (texts, views)))
}

/// Returns the table: every command's row, in the order they are listed in.
pub fn table() -> Vec<CommandSummary> {
    Command::ALL
        .iter()
        .map(|command| command.summary())
        .collect()
}

/// Writes a command's answer as JSON, which is what every way into the bench speaks.
fn json<T: Serialize>(answer: Result<T, Error>) -> Result<Value, Error> {
    serde_json::to_value(answer?).map_err(|problem| {
        Error::Internal(format!("an answer could not be written as JSON: {problem}"))
    })
}

/// Lists every command with what it is for, one a line.
pub fn listed() -> String {
    let names = Command::ALL.iter().map(Command::to_string);
    let width = names.map(|name| name.len()).max().unwrap_or(0);
    Command::ALL
        .iter()
        .map(|command| format!("  {command:width$}  {}\n", command.about()))
        .collect()
}

/// Runs one command for one person, and gives its answer as JSON. `desk` is the open project, if
/// there is one.
///
/// # Errors
///
/// [`Error::NotFound`] when the command is about the open project and none is open;
/// [`Error::Invalid`] when `person` cannot be a person's name or the arguments are not what the
/// command takes; and whatever the command itself fails with.
pub fn call(
    desk: &mut Option<Desk>,
    person: &str,
    command: Command,
    arguments: &Value,
) -> Result<Value, Error> {
    let person = project::person(person)?;
    command.run(desk, person, arguments)
}

/// One part of an answer that is sent in parts (DESIGN.md §6.1): a text arrives in reading
/// order, section by section, so that a large one starts to read at once.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "part", rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Part {
    /// The whole answer: of any command but `view`, and of a view that is not words.
    Whole {
        /// The answer, as the command gives it.
        #[ts(type = "unknown")]
        answer: Value,
    },
    /// A text begins: the answer of `view` with no section in it yet.
    Begin {
        /// The answer, with `sections` empty.
        answer: Box<views::Shown>,
    },
    /// The next section of the text.
    Section {
        /// The section.
        section: views::TextSection,
    },
    /// The text is all sent.
    End,
}

/// Runs one command for one person, and gives its answer in parts, each to `send` as it is
/// ready. A view that is words is sent as its beginning, then each section, then its end. Any
/// other answer is one part, whole.
///
/// # Errors
///
/// As [`call`]. Nothing is sent of a call that fails.
pub fn call_in_parts(
    desk: &mut Option<Desk>,
    person: &str,
    command: Command,
    arguments: &Value,
    send: &mut dyn FnMut(Part),
) -> Result<(), Error> {
    let person = project::person(person)?;
    if command != Command::View {
        let answer = command.run(desk, person, arguments)?;
        send(Part::Whole { answer });
        return Ok(());
    }
    let desk = opened(desk)?;
    let ask = view_asked(desk, person, arguments)?;
    match shown(desk, person, &ask)? {
        views::Shown::Words(mut text) => {
            let sections = std::mem::take(&mut text.sections);
            send(Part::Begin {
                answer: Box::new(views::Shown::Words(text)),
            });
            for section in sections {
                send(Part::Section { section });
            }
            send(Part::End);
        }
        whole => send(Part::Whole {
            answer: json(Ok(whole))?,
        }),
    }
    Ok(())
}
