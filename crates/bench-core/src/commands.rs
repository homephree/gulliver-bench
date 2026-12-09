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
//! A command's answer is a struct of its own, written beside the function that makes it. The table
//! turns it into JSON, which is what every way in speaks, and the page's types are generated from
//! the same structs (`tools/page-types.sh`).

use crate::kernel::Kernel;
use crate::library::Target;
use crate::project::{self, Project};
use crate::{Error, guide, library, thing, views};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;
use strum::{Display, EnumString, VariantArray};
use ts_rs::TS;

/// What the bench thread owns: the open project, and common's library loaded by Gulliver.
pub struct Desk {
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

/// One call: who is asking, and with what.
pub struct Ask<'a> {
    pub person: &'a str,
    pub arguments: &'a Value,
}

impl Ask<'_> {
    /// Returns the argument of this name, when it was given and is text.
    fn text(&self, name: &str) -> Option<&str> {
        self.arguments.get(name).and_then(Value::as_str)
    }

    /// Reads the argument `target`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when it is not written as a target.
    fn target(&self) -> Result<Target, Error> {
        self.text("target").unwrap_or_default().parse()
    }
}

/// One argument a command takes.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Argument {
    pub name: &'static str,
    /// Whether the command cannot be called without it.
    pub needed: bool,
    /// What it is and what it may be, in a sentence or two.
    pub about: &'static str,
}

impl Argument {
    /// Describes an argument the command cannot be called without.
    const fn needed(name: &'static str, about: &'static str) -> Argument {
        Argument {
            name,
            needed: true,
            about,
        }
    }

    /// Describes an argument the command can be called without.
    const fn optional(name: &'static str, about: &'static str) -> Argument {
        Argument {
            name,
            needed: false,
            about,
        }
    }
}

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
    Project,
    Library,
    Contents,
    Views,
    View,
    Thing,
    Stamp,
    Guide,
    Commands,
}

/// Makes the error for a name that is no command's.
fn no_such_command(name: &str) -> Error {
    Error::NoSuchCommand {
        name: name.to_string(),
    }
}

/// One row of the table, as `commands` answers it: a command, what it is for and what it takes.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct CommandSummary {
    pub name: Command,
    /// What the command is for, as a sentence.
    pub about: &'static str,
    pub takes: &'static [Argument],
}

/// What `stamp` answers.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Stamp {
    /// A number that changes whenever a file of the library has.
    pub stamp: u64,
}

const TARGET: Argument = Argument::needed(
    "target",
    "A schema or model on the library, with its kind: `schema:@id` or `model:@id`. `library` lists \
     them.",
);

/// What `view` takes.
const VIEW_ARGUMENTS: &[Argument] = &[
    TARGET,
    Argument::optional(
        "view",
        "Which view, as `views` names them. Without one, the first: the class map of a schema, the \
         flow of a model.",
    ),
    Argument::optional(
        "focus",
        "The thing the view starts from, for a view that starts from one: its id in full, the last \
         part of its id, or its name.",
    ),
    Argument::optional(
        "to",
        "Trace: where the paths end. Without it, everything downstream of `focus`.",
    ),
    Argument::optional(
        "depth",
        "Around a class, neighbourhood: how many links out from `focus`. 1 if not said.",
    ),
    Argument::optional(
        "group",
        "`package`, `class` (a model's elements) or `` for no grouping. Each view starts where \
         `views` says.",
    ),
    Argument::optional("nest", "Containment: the name of the link to nest by."),
    Argument::optional(
        "colour",
        "`file` colours each thing by the file that says it. Without it, by package or class.",
    ),
    Argument::optional(
        "shut",
        "A list of the ids of containers to draw shut, as one box each. The answer's `containers` \
         lists what can be.",
    ),
    Argument::optional(
        "properties",
        "true or false: each box lists its properties.",
    ),
    Argument::optional("links", "true or false: the links are drawn."),
    Argument::optional("extends", "true or false: a schema's `extends` are drawn."),
    Argument::optional("names", "true or false: each link says its name."),
    Argument::optional(
        "layout",
        "`layered`, `mrtree`, `rectpacking`, `stress` or `force`.",
    ),
    Argument::optional("direction", "`RIGHT` or `DOWN`."),
];

/// What `thing` takes.
const THING_ARGUMENTS: &[Argument] = &[
    TARGET,
    Argument::needed(
        "id",
        "The thing: its id in full, the last part of its id, or its name. `contents` lists them.",
    ),
];

/// What `guide` takes.
const GUIDE_ARGUMENTS: &[Argument] = &[Argument::optional(
    "topic",
    "A topic's name, as the list of topics gives it. Without one, the list.",
)];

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

    /// Returns the arguments the command takes.
    pub fn takes(self) -> &'static [Argument] {
        match self {
            Command::Project | Command::Library | Command::Stamp | Command::Commands => &[],
            Command::Contents | Command::Views => &[TARGET],
            Command::View => VIEW_ARGUMENTS,
            Command::Thing => THING_ARGUMENTS,
            Command::Guide => GUIDE_ARGUMENTS,
        }
    }

    /// Runs the command, and gives its answer as JSON.
    fn run(self, desk: &mut Desk, ask: &Ask) -> Result<Value, Error> {
        match self {
            Command::Project => json(Ok(desk.project.summary(ask.person))),
            Command::Library => json(library::listed(&desk.project, &desk.common)),
            Command::Contents => json(library::contents(&mut desk.common, &ask.target()?)),
            Command::Views => json(Ok(views::catalogue(&ask.target()?))),
            Command::View => json(views::view(&desk.project, &mut desk.common, ask.arguments)),
            Command::Thing => {
                let id = ask.text("id").unwrap_or_default();
                json(thing::thing(
                    &desk.project,
                    &mut desk.common,
                    &ask.target()?,
                    id,
                ))
            }
            Command::Stamp => json(desk.common.refresh().map(|stamp| Stamp { stamp })),
            Command::Guide => match ask.text("topic") {
                Some(name) => json(guide::topic(&desk.project, name)),
                None => json(Ok(guide::topics(&desk.project))),
            },
            Command::Commands => json(Ok(table())),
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
        for argument in takes {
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

    /// Checks what was given against what the command takes: an object, with every needed
    /// argument and no argument the command does not have.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`], which says what is wrong and then how the command is used.
    fn check(self, arguments: &Value) -> Result<(), Error> {
        let none = serde_json::Map::new();
        let given = match arguments {
            Value::Null => &none,
            Value::Object(given) => given,
            _ => {
                return Err(
                    self.misused("a command's arguments are an object of names and values.".into())
                );
            }
        };
        let takes = self.takes();
        let missing: Vec<&str> = takes
            .iter()
            .filter(|argument| argument.needed)
            .filter(|argument| given.get(argument.name).is_none_or(Value::is_null))
            .map(|argument| argument.name)
            .collect();
        if !missing.is_empty() {
            let names = missing.join("` and `");
            return Err(self.misused(format!("{self} needs `{names}`.")));
        }
        let stray: Vec<&str> = given
            .keys()
            .map(String::as_str)
            .filter(|key| !takes.iter().any(|argument| argument.name == *key))
            .collect();
        if !stray.is_empty() {
            let names = stray.join("`, `");
            return Err(self.misused(format!("`{names}` is not an argument of {self}.")));
        }
        Ok(())
    }

    /// Makes the error for a command called wrongly: what is wrong, then how the command is used.
    fn misused(self, wrong: String) -> Error {
        Error::Invalid(format!("{wrong}\n\n{}", self.usage()))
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
    command.check(arguments)?;
    command.run(desk, &Ask { person, arguments })
}
