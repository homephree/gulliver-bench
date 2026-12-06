//! The one table of commands (DESIGN.md §8, rule 1). The window, `gulliver-bench call` and the
//! agent's face all come through `call`, with who is asking, a command's name and its arguments as
//! JSON, and get JSON back. Nothing can be done one way and not another.
//!
//! The person is an argument of every call (rule 2). No command works out who is asking from the
//! machine.

use crate::kernel::Kernel;
use crate::project::{self, Project};
use crate::{guide, library, thing, views};
use serde_json::{Value, json};
use std::path::Path;

/// What the bench thread owns: the open project, and common's library loaded by Gulliver.
pub struct Desk {
    pub project: Project,
    common: Kernel,
}

impl Desk {
    pub fn open(project_file: &Path) -> Result<Desk, String> {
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
    fn text(&self, name: &str) -> Option<&str> {
        self.arguments.get(name).and_then(Value::as_str)
    }
}

/// An argument: its name, whether it is needed, what it is.
pub type Takes = (&'static str, bool, &'static str);

pub struct Command {
    pub name: &'static str,
    pub about: &'static str,
    pub takes: &'static [Takes],
    run: fn(&mut Desk, &Ask) -> Result<Value, String>,
}

const TARGET: Takes = (
    "target",
    true,
    "A schema or model on the library, with its kind: `schema:@id` or `model:@id`. `library` lists \
     them.",
);

pub const COMMANDS: &[Command] = &[
    Command {
        name: "project",
        about: "The open project: its title, what it is about, where its files are, and whose \
                changes these are.",
        takes: &[],
        run: about_project,
    },
    Command {
        name: "library",
        about: "What is on the library: every schema and model with the files that make it up, \
                common's tests, and any file that could not be read.",
        takes: &[],
        run: |desk, _| library::listed(&desk.project, &desk.common),
    },
    Command {
        name: "contents",
        about: "One schema's classes, or one model's elements, grouped by package.",
        takes: &[TARGET],
        run: |desk, ask| {
            library::contents(&mut desk.common, ask.text("target").unwrap_or_default())
        },
    },
    Command {
        name: "views",
        about: "The views there are of a schema or a model: what each shows, and what a person can \
                set about it.",
        takes: &[TARGET],
        run: |_, ask| views::catalogue(ask.text("target").unwrap_or_default()),
    },
    Command {
        name: "view",
        about: "One view of a schema or a model, as a picture (SVG, laid out) with what its \
                colours mean, or, for the matrix, as a grid.",
        takes: &[
            TARGET,
            (
                "view",
                false,
                "Which view, as `views` names them. Without one, the first: the class map of a \
                 schema, the flow of a model.",
            ),
            (
                "focus",
                false,
                "The thing the view starts from, for a view that starts from one: its id in full, \
                 the last part of its id, or its name.",
            ),
            (
                "to",
                false,
                "Trace: where the paths end. Without it, everything downstream of `focus`.",
            ),
            (
                "depth",
                false,
                "Around a class, neighbourhood: how many links out from `focus`. 1 if not said.",
            ),
            (
                "group",
                false,
                "`package`, `class` (a model's elements) or `` for no grouping. Each view starts \
                 where `views` says.",
            ),
            (
                "nest",
                false,
                "Containment: the name of the link to nest by.",
            ),
            (
                "colour",
                false,
                "`file` colours each thing by the file that says it. Without it, by package or \
                 class.",
            ),
            (
                "shut",
                false,
                "A list of the ids of containers to draw shut, as one box each. The answer's \
                 `containers` lists what can be.",
            ),
            (
                "properties",
                false,
                "true or false: each box lists its properties.",
            ),
            ("links", false, "true or false: the links are drawn."),
            (
                "extends",
                false,
                "true or false: a schema's `extends` are drawn.",
            ),
            ("names", false, "true or false: each link says its name."),
            (
                "layout",
                false,
                "`layered`, `mrtree`, `rectpacking`, `stress` or `force`.",
            ),
            ("direction", false, "`RIGHT` or `DOWN`."),
        ],
        run: |desk, ask| views::view(&desk.project, &mut desk.common, ask.arguments),
    },
    Command {
        name: "thing",
        about: "One class or element: what it is, its properties with the file that says each, and \
                its links out and in.",
        takes: &[
            TARGET,
            (
                "id",
                true,
                "The thing: its id in full, the last part of its id, or its name. `contents` lists \
                 them.",
            ),
        ],
        run: |desk, ask| {
            thing::thing(
                &desk.project,
                &mut desk.common,
                ask.text("target").unwrap_or_default(),
                ask.text("id").unwrap_or_default(),
            )
        },
    },
    Command {
        name: "stamp",
        about: "Looks at the library's files again. Its answer changes when any of them has: how \
                the window knows to redraw.",
        takes: &[],
        run: |desk, _| Ok(json!({ "stamp": desk.common.refresh()? })),
    },
    Command {
        name: "guide",
        about: "The guide: its topics, or one topic's text.",
        takes: &[(
            "topic",
            false,
            "A topic's name, as the list of topics gives it. Without one, the list.",
        )],
        run: |desk, ask| guide::guide(&desk.project, ask.text("topic")),
    },
    Command {
        name: "commands",
        about: "This table: every command, what it is for and what it takes.",
        takes: &[],
        run: |_, _| Ok(table()),
    },
];

fn about_project(desk: &mut Desk, ask: &Ask) -> Result<Value, String> {
    let project = &desk.project;
    let mine = project.changes_of(ask.person);
    let place = |path: &Path, holds: &str| {
        json!({
            "path": project.shown(path) + if path.is_dir() { "/" } else { "" },
            "holds": holds,
            "there": path.exists(),
        })
    };
    let mut places = vec![
        place(
            &project.file,
            "The project file: the title, and where the rest is.",
        ),
        place(
            &project.library,
            "Gulliver's library file: the schemas and models that make up common.",
        ),
        place(
            &project.tests,
            "Common's regression tests: what the agreed model must say.",
        ),
        place(&project.variants, "Shared variants, one folder each."),
        place(
            &mine,
            "Your own changes, one folder for each variant you are working on. Made when you first \
             change something.",
        ),
    ];
    if let Some(legend) = &project.legend {
        places.insert(
            2,
            place(
                legend,
                "The legend: the bands of the map, which class sits in which.",
            ),
        );
    }
    Ok(json!({
        "title": project.title,
        "about": project.about,
        "directory": project.directory.display().to_string(),
        "person": ask.person,
        "variant": "common",
        "places": places,
    }))
}

/// The table as data.
pub fn table() -> Value {
    let takes = |command: &Command| -> Vec<Value> {
        command
            .takes
            .iter()
            .map(|(name, needed, about)| json!({ "name": name, "needed": needed, "about": about }))
            .collect()
    };
    let rows: Vec<Value> = COMMANDS
        .iter()
        .map(|c| json!({ "name": c.name, "about": c.about, "takes": takes(c) }))
        .collect();
    json!(rows)
}

impl Command {
    /// The command in full: what it does, each argument, and a line to copy.
    pub fn usage(&self) -> String {
        let mut out = format!("{}\n  {}\n", self.name, self.about);
        if self.takes.is_empty() {
            out.push_str("\n  It takes no arguments.\n");
        }
        for (name, needed, about) in self.takes {
            out.push_str(&format!(
                "\n  {name}{}\n      {about}\n",
                if *needed { "  (needed)" } else { "" }
            ));
        }
        let example: Vec<String> = self
            .takes
            .iter()
            .filter(|(_, needed, _)| *needed)
            .map(|(name, _, _)| format!("\"{name}\": \"…\""))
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
}

/// Every command with what it is for, one a line.
pub fn listed() -> String {
    let width = COMMANDS.iter().map(|c| c.name.len()).max().unwrap_or(0);
    COMMANDS
        .iter()
        .map(|c| format!("  {:width$}  {}\n", c.name, c.about))
        .collect()
}

pub fn call(desk: &mut Desk, person: &str, name: &str, arguments: &Value) -> Result<Value, String> {
    let person = project::person(person)?;
    let Some(command) = COMMANDS.iter().find(|command| command.name == name) else {
        return Err(format!(
            "there is no command named {name}. The commands:\n{}",
            listed()
        ));
    };
    let empty = serde_json::Map::new();
    let given = match arguments {
        Value::Null => &empty,
        Value::Object(given) => given,
        _ => {
            return Err(format!(
                "a command's arguments are an object of names and values.\n\n{}",
                command.usage()
            ));
        }
    };
    let missing: Vec<&str> = command
        .takes
        .iter()
        .filter(|(name, needed, _)| *needed && given.get(*name).is_none_or(Value::is_null))
        .map(|(name, _, _)| *name)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{name} needs `{}`.\n\n{}",
            missing.join("` and `"),
            command.usage()
        ));
    }
    let stray: Vec<&str> = given
        .keys()
        .map(String::as_str)
        .filter(|key| !command.takes.iter().any(|(name, _, _)| name == key))
        .collect();
    if !stray.is_empty() {
        return Err(format!(
            "`{}` is not an argument of {name}.\n\n{}",
            stray.join("`, `"),
            command.usage()
        ));
    }
    (command.run)(desk, &Ask { person, arguments })
}
