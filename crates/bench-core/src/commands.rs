//! The one table of commands (DESIGN.md §8, rule 1). The window, `gulliver-bench call` and the
//! agent's face all come through `call`, with who is asking, a command's name and its arguments as
//! JSON, and get JSON back. Nothing can be done one way and not another.
//!
//! The person is an argument of every call (rule 2). No command works out who is asking from the
//! machine.
//!
//! A command's answer is a struct of its own, written beside the function that makes it. The table
//! turns it into JSON, which is what every way in speaks, and the page's types are generated from
//! the same structs (`tools/page-types.sh`).

use crate::kernel::Kernel;
use crate::project::{self, Project};
use crate::{Error, guide, library, thing, views};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;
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

/// One row of the table: a command, what it is for and what it takes. `commands` answers every row.
#[derive(Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Command {
    pub name: &'static str,
    /// What the command is for, as a sentence.
    pub about: &'static str,
    pub takes: &'static [Argument],
    /// Runs the command, and gives its answer as JSON.
    #[serde(skip)]
    #[ts(skip)]
    run: fn(&mut Desk, &Ask) -> Result<Value, Error>,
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

pub const COMMANDS: &[Command] = &[
    Command {
        name: "project",
        about: "The open project: its title, what it is about, where its files are, and whose \
                changes these are.",
        takes: &[],
        run: |desk, ask| json(Ok(desk.project.summary(ask.person))),
    },
    Command {
        name: "library",
        about: "What is on the library: every schema and model with the files that make it up, \
                common's tests, and any file that could not be read.",
        takes: &[],
        run: |desk, _| json(library::listed(&desk.project, &desk.common)),
    },
    Command {
        name: "contents",
        about: "One schema's classes, or one model's elements, grouped by package.",
        takes: &[TARGET],
        run: |desk, ask| {
            let target = ask.text("target").unwrap_or_default();
            json(library::contents(&mut desk.common, target))
        },
    },
    Command {
        name: "views",
        about: "The views there are of a schema or a model: what each shows, and what a person can \
                set about it.",
        takes: &[TARGET],
        run: |_, ask| json(views::catalogue(ask.text("target").unwrap_or_default())),
    },
    Command {
        name: "view",
        about: "One view of a schema or a model, as a picture (SVG, laid out) with what its \
                colours mean, or, for the matrix, as a grid.",
        takes: &[
            TARGET,
            Argument::optional(
                "view",
                "Which view, as `views` names them. Without one, the first: the class map of a \
                 schema, the flow of a model.",
            ),
            Argument::optional(
                "focus",
                "The thing the view starts from, for a view that starts from one: its id in full, \
                 the last part of its id, or its name.",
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
                "`package`, `class` (a model's elements) or `` for no grouping. Each view starts \
                 where `views` says.",
            ),
            Argument::optional("nest", "Containment: the name of the link to nest by."),
            Argument::optional(
                "colour",
                "`file` colours each thing by the file that says it. Without it, by package or \
                 class.",
            ),
            Argument::optional(
                "shut",
                "A list of the ids of containers to draw shut, as one box each. The answer's \
                 `containers` lists what can be.",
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
        ],
        run: |desk, ask| json(views::view(&desk.project, &mut desk.common, ask.arguments)),
    },
    Command {
        name: "thing",
        about: "One class or element: what it is, its properties with the file that says each, and \
                its links out and in.",
        takes: &[
            TARGET,
            Argument::needed(
                "id",
                "The thing: its id in full, the last part of its id, or its name. `contents` lists \
                 them.",
            ),
        ],
        run: |desk, ask| {
            let target = ask.text("target").unwrap_or_default();
            let id = ask.text("id").unwrap_or_default();
            json(thing::thing(&desk.project, &mut desk.common, target, id))
        },
    },
    Command {
        name: "stamp",
        about: "Looks at the library's files again. Its answer changes when any of them has: how \
                the window knows to redraw.",
        takes: &[],
        run: |desk, _| json(desk.common.refresh().map(|stamp| Stamp { stamp })),
    },
    Command {
        name: "guide",
        about: "The guide: its topics, or one topic's text.",
        takes: &[Argument::optional(
            "topic",
            "A topic's name, as the list of topics gives it. Without one, the list.",
        )],
        run: |desk, ask| match ask.text("topic") {
            Some(name) => json(guide::topic(&desk.project, name)),
            None => json(Ok(guide::topics(&desk.project))),
        },
    },
    Command {
        name: "commands",
        about: "This table: every command, what it is for and what it takes.",
        takes: &[],
        run: |_, _| json(Ok(table())),
    },
];

/// Returns the table. A row cannot name the table it is in, so `commands` asks here.
fn table() -> &'static [Command] {
    COMMANDS
}

/// Writes a command's answer as JSON, which is what every way into the bench speaks.
fn json<T: Serialize>(answer: Result<T, Error>) -> Result<Value, Error> {
    serde_json::to_value(answer?).map_err(|problem| {
        Error::Internal(format!("an answer could not be written as JSON: {problem}"))
    })
}

impl Command {
    /// Describes the command in full: what it does, each argument, and a line to copy.
    pub fn usage(&self) -> String {
        let mut out = format!("{}\n  {}\n", self.name, self.about);
        if self.takes.is_empty() {
            out.push_str("\n  It takes no arguments.\n");
        }
        for argument in self.takes {
            let needed = if argument.needed { "  (needed)" } else { "" };
            out.push_str(&format!(
                "\n  {}{needed}\n      {}\n",
                argument.name, argument.about
            ));
        }
        let example: Vec<String> = self
            .takes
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
            "\n  gulliver-bench call {}{arguments} --project bench.yaml\n",
            self.name
        ));
        out
    }

    /// Checks what was given against what the command takes: an object, with every needed
    /// argument and no argument the command does not have.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`], which says what is wrong and then how the command is used.
    fn check(&self, arguments: &Value) -> Result<(), Error> {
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
        let missing: Vec<&str> = self
            .takes
            .iter()
            .filter(|argument| argument.needed)
            .filter(|argument| given.get(argument.name).is_none_or(Value::is_null))
            .map(|argument| argument.name)
            .collect();
        if !missing.is_empty() {
            let names = missing.join("` and `");
            return Err(self.misused(format!("{} needs `{names}`.", self.name)));
        }
        let stray: Vec<&str> = given
            .keys()
            .map(String::as_str)
            .filter(|key| !self.takes.iter().any(|argument| argument.name == *key))
            .collect();
        if !stray.is_empty() {
            let names = stray.join("`, `");
            return Err(self.misused(format!("`{names}` is not an argument of {}.", self.name)));
        }
        Ok(())
    }

    /// Makes the error for a command called wrongly: what is wrong, then how the command is used.
    fn misused(&self, wrong: String) -> Error {
        Error::Invalid(format!("{wrong}\n\n{}", self.usage()))
    }
}

/// Lists every command with what it is for, one a line.
pub fn listed() -> String {
    let width = COMMANDS.iter().map(|c| c.name.len()).max().unwrap_or(0);
    COMMANDS
        .iter()
        .map(|c| format!("  {:width$}  {}\n", c.name, c.about))
        .collect()
}

/// Runs one command of the table for one person, and gives its answer as JSON.
///
/// # Errors
///
/// [`Error::NoSuchCommand`] when the table has no command called `name`; [`Error::Invalid`] when
/// `person` cannot be a person's name or the arguments are not what the command takes; and
/// whatever the command itself fails with.
pub fn call(desk: &mut Desk, person: &str, name: &str, arguments: &Value) -> Result<Value, Error> {
    let person = project::person(person)?;
    let command = COMMANDS
        .iter()
        .find(|command| command.name == name)
        .ok_or_else(|| Error::NoSuchCommand {
            name: name.to_string(),
        })?;
    command.check(arguments)?;
    (command.run)(desk, &Ask { person, arguments })
}
