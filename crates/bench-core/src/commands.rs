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

use crate::kernel::Kernel;
use crate::library::OfTarget;
use crate::project::{self, Project};
use crate::{Error, guide, library, thing, views};
use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use schemars::{JsonSchema, Schema};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use strum::{Display, EnumString, VariantArray};
use ts_rs::TS;

/// What the bench thread owns: the open project, and common's library loaded by Gulliver.
pub struct Desk {
    /// The open project.
    pub project: Project,
    common: Kernel,
}

impl Desk {
    /// Opens a project and loads its library.
    ///
    /// # Errors
    ///
    /// As [`Project::read`], and [`Error::Project`] when Gulliver cannot read the library.
    pub fn open(project_file: &Path) -> Result<Desk, Error> {
        let project = Project::read(project_file)?;
        let common = Kernel::open(project.library.parent().unwrap_or(&project.directory), &[])?;
        Ok(Desk { project, common })
    }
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, Display, EnumString, VariantArray)]
#[serde(rename_all = "lowercase")]
#[strum(
    serialize_all = "lowercase",
    parse_err_ty = Error,
    parse_err_fn = no_such_command
)]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Command {
    /// The open project, and whose changes these are.
    Project,
    /// What is on the library.
    Library,
    /// One schema's classes, or one model's elements, by package.
    Contents,
    /// The views there are of a schema or a model.
    Views,
    /// One view of a schema or a model.
    View,
    /// One class or element, as the properties pane shows it.
    Thing,
    /// Whether the library's files have changed.
    Stamp,
    /// The guide's topics, or one of them.
    Guide,
    /// This table.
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
    pub about: &'static str,
    /// The arguments it takes.
    pub takes: Vec<Argument>,
}

/// What `stamp` answers.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Stamp {
    /// A number that changes whenever a file of the library has.
    pub stamp: u64,
}

impl Command {
    /// Every command, in the order they are listed in.
    pub const ALL: &'static [Command] = <Command as VariantArray>::VARIANTS;

    /// Returns what the command is for, as a sentence.
    pub fn about(self) -> &'static str {
        match self {
            Command::Project => {
                "The open project: its title, what it is about, where its files are, and whose \
                 changes these are."
            }
            Command::Library => {
                "What is on the library: every schema and model with the files that make it up, \
                 common's tests, and any file that could not be read."
            }
            Command::Contents => {
                "One schema's classes, or one model's elements, grouped by package."
            }
            Command::Views => {
                "The views there are of a schema or a model: what each shows, and what a person can \
                 set about it."
            }
            Command::View => {
                "One view of a schema or a model, as a picture (SVG, laid out) with what its \
                 colours mean, or, for the matrix, as a grid."
            }
            Command::Thing => {
                "One class or element: what it is, its properties with the file that says each, and \
                 its links out and in."
            }
            Command::Stamp => {
                "Looks at the library's files again. Its answer changes when any of them has: how \
                 the window knows to redraw."
            }
            Command::Guide => "The guide: its topics, or one topic's text.",
            Command::Commands => "This table: every command, what it is for and what it takes.",
        }
    }

    /// Returns the JSON Schema of what the command takes: an object, each argument a property
    /// described by the comment on its field.
    pub fn schema(self) -> JsonObject {
        match self {
            Command::Project | Command::Library | Command::Stamp | Command::Commands => {
                schema_of::<Nothing>()
            }
            Command::Contents | Command::Views => schema_of::<OfTarget>(),
            Command::View => schema_of::<views::Ask>(),
            Command::Thing => schema_of::<thing::Ask>(),
            Command::Guide => schema_of::<guide::Ask>(),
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

    /// Runs the command for one person, and gives its answer as JSON.
    fn run(self, desk: &mut Desk, person: &str, arguments: &Value) -> Result<Value, Error> {
        let (project, common) = (&desk.project, &mut desk.common);
        match self {
            Command::Project => {
                let Nothing {} = self.read(arguments)?;
                json(Ok(project.summary(person)))
            }
            Command::Library => {
                let Nothing {} = self.read(arguments)?;
                json(library::listed(project, common))
            }
            Command::Contents => {
                let OfTarget { target } = self.read(arguments)?;
                json(library::contents(common, &target))
            }
            Command::Views => {
                let OfTarget { target } = self.read(arguments)?;
                json(Ok(views::catalogue(&target)))
            }
            Command::View => json(views::view(project, common, &self.read(arguments)?)),
            Command::Thing => json(thing::thing(project, common, &self.read(arguments)?)),
            Command::Stamp => {
                let Nothing {} = self.read(arguments)?;
                json(common.refresh().map(|stamp| Stamp { stamp }))
            }
            Command::Guide => match self.read(arguments)? {
                guide::Ask { topic: Some(name) } => json(guide::topic(project, &name)),
                guide::Ask { topic: None } => json(Ok(guide::topics(project))),
            },
            Command::Commands => {
                let Nothing {} = self.read(arguments)?;
                json(Ok(table()))
            }
        }
    }

    /// Returns the command's row of the table: its name, what it is for and what it takes.
    pub fn summary(self) -> CommandSummary {
        CommandSummary {
            name: self,
            about: self.about(),
            takes: self.takes(),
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

/// Runs one command for one person, and gives its answer as JSON.
///
/// # Errors
///
/// [`Error::Invalid`] when `person` cannot be a person's name or the arguments are not what the
/// command takes; and whatever the command itself fails with.
pub fn call(
    desk: &mut Desk,
    person: &str,
    command: Command,
    arguments: &Value,
) -> Result<Value, Error> {
    let person = project::person(person)?;
    command.run(desk, person, arguments)
}
