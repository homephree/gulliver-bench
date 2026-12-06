//! The guide (DESIGN.md §9): the program's documentation, as short topics. They are compiled in
//! from `crates/bench-core/guide/`; a project may add its own, or replace one of ours, in its
//! `guide/` folder.

use crate::project::Project;
use serde_json::{Value, json};

macro_rules! topics {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../guide/", $name, ".md")))),*]
    };
}

/// The program's topics, in reading order.
pub const TOPICS: &[(&str, &str)] = topics![
    "what-this-is",
    "opening-a-project",
    "the-library-and-packages",
    "views",
    "the-map",
    "selecting",
    "where-files-go",
    "the-command-line"
];

struct Topic {
    name: String,
    title: String,
    about: String,
    body: String,
    projects: bool,
}

/// A topic's file: `title:` and `about:` between two lines of `---`, then the text.
fn read(name: &str, text: &str, projects: bool) -> Topic {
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
    Topic {
        name: name.to_string(),
        title,
        about,
        body: body.trim().to_string(),
        projects,
    }
}

fn all(project: &Project) -> Vec<Topic> {
    let mut topics: Vec<Topic> = TOPICS
        .iter()
        .map(|(name, text)| read(name, text, false))
        .collect();
    let mut own: Vec<_> = std::fs::read_dir(project.directory.join("guide"))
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
        let topic = read(name, &text, true);
        match topics.iter_mut().find(|t| t.name == name) {
            Some(ours) => *ours = topic,
            None => topics.push(topic),
        }
    }
    topics
}

/// The list of topics, or one topic with its text.
pub fn guide(project: &Project, name: Option<&str>) -> Result<Value, String> {
    let topics = all(project);
    let line = |t: &Topic| {
        json!({
            "name": t.name,
            "title": t.title,
            "about": t.about,
            "projects": t.projects,
        })
    };
    match name {
        None => Ok(json!({ "topics": topics.iter().map(line).collect::<Vec<_>>() })),
        Some(name) => match topics.iter().find(|t| t.name == name) {
            Some(topic) => {
                let mut out = line(topic);
                out["body"] = json!(topic.body);
                Ok(out)
            }
            None => Err(format!(
                "the guide has no topic named `{name}`. Its topics: {}.",
                topics
                    .iter()
                    .map(|t| t.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        },
    }
}
