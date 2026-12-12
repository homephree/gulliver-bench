//! The skills (DESIGN.md §7): how to do the things an agent is here to do, each a short method in
//! Markdown. They are compiled in from `crates/bench-core/skills/`; a project may add its own, or
//! replace one of ours, in its `skills/` folder. A skill is read as a topic of the guide is.

use crate::Error;
use crate::guide::{self, Topic, Topics};
use crate::project::Project;
use schemars::JsonSchema;
use serde::Deserialize;

macro_rules! skills {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../skills/", $name, ".md")))),*]
    };
}

/// The program's skills, in the order they are listed in.
pub const SKILLS: &[(&str, &str)] = skills![
    "working-in-a-variant",
    "querying",
    "making-a-view",
    "reading-a-check",
    "the-schema-loop"
];

/// The folder of a project that holds its own skills.
const FOLDER: &str = "skills";

/// What `skill` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// A skill's name, as the list of skills gives it. Without one, the list.
    pub name: Option<String>,
}

/// Lists the skills, each with what it is for.
pub fn skills(project: &Project) -> Topics {
    let all = guide::read_all(SKILLS, &project.directory.join(FOLDER));
    Topics {
        topics: all.into_iter().map(|skill| skill.summary).collect(),
    }
}

/// Finds one skill, with its method.
///
/// # Errors
///
/// [`Error::NotFound`] when there is no skill of that name. The error lists the skills.
pub fn skill(project: &Project, name: &str) -> Result<Topic, Error> {
    let all = guide::read_all(SKILLS, &project.directory.join(FOLDER));
    let known: Vec<&str> = all
        .iter()
        .map(|skill| skill.summary.name.as_str())
        .collect();
    let missing = Error::NotFound(format!(
        "there is no skill named `{name}`. The skills: {}.",
        known.join(", ")
    ));
    all.into_iter()
        .find(|skill| skill.summary.name == name)
        .ok_or(missing)
}
