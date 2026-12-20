//! The guide (DESIGN.md §9): the program's documentation, as short topics. They are compiled in
//! from `crates/bench-core/guide/`; a project may add its own, or replace one of ours, in its
//! `guide/` folder.

use crate::Error;
use crate::project::Project;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;
use ts_rs::TS;

macro_rules! topics {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../guide/", $name, ".md")))),*]
    };
}

/// The program's topics, in reading order.
pub const TOPICS: &[(&str, &str)] = topics![
    "what-this-is",
    "installing",
    "opening-a-project",
    "in-a-codespace",
    "the-library-and-packages",
    "views",
    "the-map",
    "filtering",
    "saved-views",
    "asking-for-a-view",
    "selecting",
    "finding-your-way",
    "variants",
    "editing",
    "sharing",
    "compacting",
    "adopting",
    "comparing",
    "texts",
    "working-with-an-agent",
    "reading-a-check",
    "where-files-go",
    "the-command-line",
    "licences"
];

/// What `guide` answers when no topic is asked for: every topic there is, in reading order.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Topics {
    /// The topics, in reading order.
    pub topics: Vec<TopicSummary>,
}

/// A topic of the guide, without its text.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TopicSummary {
    /// What the topic is asked for by: its file's name, without `.md`.
    pub name: String,
    /// What a person reads as the topic's name.
    pub title: String,
    /// What the topic is about, in a line.
    pub about: String,
    /// Whether the topic is the project's own, and not one of the program's.
    pub projects: bool,
}

/// What `guide` answers for one topic: the topic with its text.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Topic {
    /// The topic's name, its title and what it is about.
    #[serde(flatten)]
    pub summary: TopicSummary,
    /// The topic's text, in Markdown.
    pub body: String,
}

/// Whose a topic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    /// One of the program's, compiled in.
    Ours,
    /// The project's own, from its folder.
    Projects,
}

/// Reads a topic's file: `title:` and `about:` between two lines of `---`, then the text.
fn read(name: &str, text: &str, whose: Whose) -> Topic {
    let (mut title, mut about, mut body) = (name.replace('-', " "), String::new(), text);
    if let Some(rest) = text.strip_prefix("---\n")
        && let Some((head, after)) = rest.split_once("\n---\n")
    {
        body = after;
        for line in head.lines() {
            if let Some(said) = line.strip_prefix("title:") {
                title = said.trim().to_string();
            } else if let Some(said) = line.strip_prefix("about:") {
                about = said.trim().to_string();
            }
        }
    }
    let summary = TopicSummary {
        name: name.to_string(),
        title,
        about,
        projects: whose == Whose::Projects,
    };
    Topic {
        summary,
        body: body.trim().to_string(),
    }
}

/// Reads every topic: the program's, with the project's own added or put in place of ours.
fn all(project: &Project) -> Vec<Topic> {
    read_all(TOPICS, &project.directory.join("guide"))
}

/// Reads the topics compiled in as `ours`, with those in a project's `folder` added or put in
/// place of ours of the same name.
pub(crate) fn read_all(ours: &[(&str, &str)], folder: &Path) -> Vec<Topic> {
    let mut topics: Vec<Topic> = ours
        .iter()
        .map(|(name, text)| read(name, text, Whose::Ours))
        .collect();
    let mut own: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .collect();
    own.sort();
    for path in own {
        let (Some(name), Ok(text)) = (
            path.file_stem().and_then(|stem| stem.to_str()),
            std::fs::read_to_string(&path),
        ) else {
            continue;
        };
        let topic = read(name, &text, Whose::Projects);
        match topics.iter_mut().find(|ours| ours.summary.name == name) {
            Some(ours) => *ours = topic,
            None => topics.push(topic),
        }
    }
    topics
}

/// What `guide` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// A topic's name, as the list of topics gives it. Without one, the list.
    pub topic: Option<String>,
}

/// Lists the guide's topics, in reading order.
pub fn topics(project: &Project) -> Topics {
    let topics = all(project)
        .into_iter()
        .map(|topic| topic.summary)
        .collect();
    Topics { topics }
}

/// Finds one topic of the guide, with its text.
///
/// # Errors
///
/// [`Error::NotFound`] when the guide has no topic of that name. The error lists the topics.
pub fn topic(project: &Project, name: &str) -> Result<Topic, Error> {
    let topics = all(project);
    let known: Vec<&str> = topics
        .iter()
        .map(|topic| topic.summary.name.as_str())
        .collect();
    let missing = Error::NotFound(format!(
        "the guide has no topic named `{name}`. Its topics: {}.",
        known.join(", ")
    ));
    topics
        .into_iter()
        .find(|topic| topic.summary.name == name)
        .ok_or(missing)
}
