//! Asking for a view in words, from the bench itself (docs/QUERY-VIEWS.md §4 and §15: Q4).
//!
//! The bench asks no model itself and keeps no key. It runs **Claude Code**, the program a person
//! already has and is signed in to, once for each request: with no terminal, attached to this
//! bench's own MCP face for the same person, and allowed only the tools that read the project and
//! the one that keeps a view. The agent follows the skill `making-a-view`, as it does when it is
//! asked from its own window (Q3), and what it keeps is a saved view like any other.
//!
//! Asking takes a minute or so, and the bench is not to stand still for it. So `ask` starts the
//! agent and answers at once, and `asked` says how it is going. What was kept is not taken from
//! what the agent says: it is the saved views of the person's own that are new or written again.

use crate::Error;
use crate::commands::Command;
use crate::library::Target;
use crate::project::Project;
use crate::saved::VIEW_ENDING;
use crate::variant::Variant;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};
use ts_rs::TS;
use wait_timeout::ChildExt;
use walkdir::WalkDir;

/// The environment variable that names the program to ask, in place of Claude Code found on this
/// machine. It is run as Claude Code is.
pub const ASKER: &str = "GULLIVER_BENCH_ASKER";

/// What Claude Code's program is called.
const CLAUDE: &str = "claude";

/// Where Claude Code is installed when it is not on the path a window is started with.
const INSTALLED_IN: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin"];
/// The same, under the person's home folder.
const INSTALLED_AT_HOME: &[&str] = &[".local/bin", ".claude/local", ".npm-global/bin"];

/// How long an agent is given before it is stopped.
const LIMIT: Duration = Duration::from_secs(300);

/// What the bench's MCP face is called in the agent's configuration.
const SERVER: &str = "bench";

/// The commands the agent is allowed: those that read, and the one that keeps a view.
const ALLOWED: &[Command] = &[
    Command::Skill,
    Command::Library,
    Command::Variants,
    Command::Digest,
    Command::Selectable,
    Command::Views,
    Command::View,
    Command::Query,
    Command::Find,
    Command::Contents,
    Command::Thing,
    Command::SavedViews,
    Command::SaveView,
];

/// What `ask` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// What is wanted, in the person's own words: "every service nobody owns".
    pub prompt: String,
    /// The variant the view is kept in. Asked of common, it goes into the person's own variant
    /// `draft`.
    #[serde(default)]
    pub variant: Variant,
    /// The schema or model the person is looking at: the view is of that unless the words say
    /// otherwise.
    pub target: Option<Target>,
    /// Whether to wait for the agent to finish before answering. A window does not; the command
    /// line does.
    #[serde(default)]
    pub wait: Wait,
}

/// Whether `ask` waits for the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Wait {
    /// Answer at once: `asked` says how it is going.
    #[default]
    No,
    /// Answer when the agent has finished.
    Yes,
}

/// What `asked` takes.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Which {
    /// The request, by the number `ask` gave it.
    pub id: u64,
}

/// How far a request has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Stage {
    /// The agent is at work.
    Asking,
    /// The agent has finished: `said` is its answer, and `kept` the views it kept.
    Answered,
    /// The agent could not be run to its end: `said` is why.
    Failed,
}

/// A saved view the agent kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct AskedView {
    /// The variant it was kept in.
    pub variant: String,
    /// Its name, as `saved-views` lists it and `view` takes it as `saved`.
    pub name: String,
}

/// What `ask` and `asked` answer: one request, and how far it has got.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Asked {
    /// The request's number, which `asked` takes.
    pub id: u64,
    /// The words that were asked.
    pub prompt: String,
    /// How far it has got.
    pub stage: Stage,
    /// What the agent said when it finished, or why it could not.
    pub said: String,
    /// The saved views it kept: the person's own that are new, or written again.
    pub kept: Vec<AskedView>,
}

/// The requests a bench has been given, each by its number.
#[derive(Debug, Default)]
pub struct Requests {
    last: u64,
    all: HashMap<u64, Arc<Mutex<Asked>>>,
}

/// The saved views a person has of their own, each file with when it was last written.
#[derive(Debug, PartialEq, Eq)]
struct Mine {
    folder: PathBuf,
    written: BTreeMap<PathBuf, SystemTime>,
}

impl Mine {
    /// Looks at a person's own saved views: `changes/<person>/<variant>/views/<name>.view.yaml`.
    fn of(project: &Project, person: &str) -> Mine {
        let folder = project.changes_of(person);
        let files = WalkDir::new(&folder).min_depth(3).max_depth(3);
        let written = files
            .into_iter()
            .filter_map(Result::ok)
            .filter(|file| file.file_name().to_string_lossy().ends_with(VIEW_ENDING))
            .filter_map(|file| {
                let when = file.metadata().ok()?.modified().ok()?;
                Some((file.into_path(), when))
            })
            .collect();
        Mine { folder, written }
    }

    /// The views that are here and were not in `before`, or have been written since.
    fn since(&self, before: &Mine) -> Vec<AskedView> {
        let fresh =
            |(file, when): &(&PathBuf, &SystemTime)| before.written.get(*file) != Some(*when);
        let made = |(file, _): (&PathBuf, &SystemTime)| {
            let mut parts = file.strip_prefix(&self.folder).ok()?.iter();
            let variant = parts.next()?.to_string_lossy().into_owned();
            let name = parts.next_back()?.to_string_lossy();
            Some(AskedView {
                variant,
                name: name.strip_suffix(VIEW_ENDING)?.to_string(),
            })
        };
        self.written.iter().filter(fresh).filter_map(made).collect()
    }
}

/// Finds the program to ask: the one [`ASKER`] names, or Claude Code where it is installed.
///
/// # Errors
///
/// [`Error::Project`] when there is none, which says how to have one.
fn asker() -> Result<PathBuf, Error> {
    if let Some(named) = std::env::var_os(ASKER) {
        return Ok(PathBuf::from(named));
    }
    let mut folders: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect())
        .unwrap_or_default();
    folders.extend(INSTALLED_IN.iter().map(PathBuf::from));
    if let Some(home) = std::env::home_dir() {
        folders.extend(INSTALLED_AT_HOME.iter().map(|folder| home.join(folder)));
    }
    let path: Option<OsString> = std::env::join_paths(folders).ok();
    which::which_in(CLAUDE, path, ".").map_err(|_| {
        Error::Project(format!(
            "asking in words needs Claude Code, and `{CLAUDE}` was not found on this machine. \
             Install it and sign in (https://claude.com/claude-code), or name the program in the \
             environment variable {ASKER}. The guide's topic `asking-for-a-view` says more."
        ))
    })
}

/// What the agent is told to do.
fn words(person: &str, ask: &Ask) -> String {
    let looking = ask.target.as_ref().map_or_else(String::new, |target| {
        format!(" They are looking at `{target}`: the view is of that unless they say otherwise.")
    });
    format!(
        "You are asked for a view in Gulliver Bench, by {person}, from the bench's own window. \
         Read the skill `making-a-view` with the tool `skill`, and follow it. Keep one view with \
         `save-view`, in the variant `{variant}`, and give `prompt` as the request below, word for \
         word.{looking} Ask nothing back: nobody is there to answer, so where the request can be \
         read two ways take the likelier and say which you took. Change nothing else. If the \
         request cannot be made into a view, keep nothing and say why.\n\n\
         End with one or two plain sentences for {person}: what the view shows, and how many \
         things it keeps. No Markdown.\n\nThe request: {prompt}",
        variant = String::from(ask.variant.clone()),
        prompt = ask.prompt.trim(),
    )
}

/// How the agent is to reach this bench: its MCP face, for the same project and person.
fn configuration(project: &Project, person: &str) -> Result<String, Error> {
    let bench = std::env::current_exe()
        .map_err(|e| Error::Internal(format!("the bench cannot tell where it is itself: {e}")))?;
    let server = serde_json::json!({
        "command": bench,
        "args": ["mcp", project.file, "--as", person],
    });
    Ok(serde_json::json!({ "mcpServers": { SERVER: server } }).to_string())
}

/// Starts the agent on a request. What it says goes into `said`.
///
/// # Errors
///
/// [`Error::Project`] when the program cannot be started.
fn started(
    program: &Path,
    project: &Project,
    person: &str,
    ask: &Ask,
    said: &File,
) -> Result<Child, Error> {
    let allowed: Vec<String> = ALLOWED
        .iter()
        .map(|command| format!("mcp__{SERVER}__{command}"))
        .collect();
    let unstarted = |e: std::io::Error| {
        Error::Project(format!("{} could not be started: {e}", program.display()))
    };
    let mut child = std::process::Command::new(program)
        .arg("--print")
        .args(["--mcp-config", &configuration(project, person)?])
        .arg("--strict-mcp-config")
        .args(["--tools", ""])
        .args(["--allowedTools", &allowed.join(",")])
        .arg("--no-session-persistence")
        .current_dir(&project.directory)
        .env("GULLIVER_BENCH_PROJECT", &project.file)
        .env("GULLIVER_BENCH_PERSON", person)
        .env("GULLIVER_BENCH_VARIANT", String::from(ask.variant.clone()))
        .stdin(Stdio::piped())
        .stdout(said.try_clone().map_err(unstarted)?)
        .stderr(said.try_clone().map_err(unstarted)?)
        .spawn()
        .map_err(unstarted)?;
    // The request goes in as the program's input, so no word of it is read as an option.
    if let Some(mut input) = child.stdin.take() {
        input
            .write_all(words(person, ask).as_bytes())
            .map_err(unstarted)?;
    }
    Ok(child)
}

/// Waits for the agent, and stops it when it has taken too long. The answer is what it said, and
/// whether it came to its end.
fn finished(mut child: Child, mut said: File) -> (Stage, String) {
    let ended = child.wait_timeout(LIMIT);
    let mut text = String::new();
    let _ = said.rewind();
    let _ = said.read_to_string(&mut text);
    let text = text.trim().to_string();
    match ended {
        Ok(Some(status)) if status.success() => (Stage::Answered, text),
        Ok(Some(status)) => (
            Stage::Failed,
            format!("The agent stopped ({status}). {text}"),
        ),
        Ok(None) => {
            let _ = child.kill();
            let _ = child.wait();
            let minutes = LIMIT.as_secs() / 60;
            (
                Stage::Failed,
                format!("The agent was stopped after {minutes} minutes. {text}"),
            )
        }
        Err(problem) => (
            Stage::Failed,
            format!("The agent could not be waited for: {problem}"),
        ),
    }
}

impl Requests {
    /// Starts an agent on a request, and answers how far it has got: begun, or, when the request
    /// says to wait, finished.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when nothing is asked; [`Error::Project`] when there is no program to
    /// ask, or it cannot be started.
    pub fn ask(&mut self, project: &Project, person: &str, ask: &Ask) -> Result<Asked, Error> {
        if ask.prompt.trim().is_empty() {
            return Err(Error::Invalid(
                "say in `prompt` what you want to see: \"every service nobody owns\".".into(),
            ));
        }
        let program = asker()?;
        let unkept =
            |e: std::io::Error| Error::Project(format!("what the agent says cannot be kept: {e}"));
        let said = tempfile::tempfile().map_err(unkept)?;
        let before = Mine::of(project, person);
        let child = started(&program, project, person, ask, &said)?;
        self.last += 1;
        let request = Arc::new(Mutex::new(Asked {
            id: self.last,
            prompt: ask.prompt.trim().to_string(),
            stage: Stage::Asking,
            said: String::new(),
            kept: Vec::new(),
        }));
        self.all.insert(self.last, Arc::clone(&request));
        let waiting = watched(
            child,
            said,
            before,
            (project.clone(), person.to_string()),
            &request,
        );
        if ask.wait == Wait::Yes {
            let _ = waiting.join();
        }
        Ok(read(&request))
    }

    /// Says how far a request has got.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when this bench was given no request of that number.
    pub fn asked(&self, which: Which) -> Result<Asked, Error> {
        let Which { id } = which;
        self.all
            .get(&id)
            .map(|request| read(request))
            .ok_or_else(|| {
                Error::NotFound(format!(
                    "this bench was asked nothing numbered {id}. `ask` gives a request its number."
                ))
            })
    }
}

/// Reads a request as it now stands.
fn read(request: &Mutex<Asked>) -> Asked {
    request
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Waits for the agent on a thread of its own, and writes into the request what came of it.
fn watched(
    child: Child,
    said: File,
    before: Mine,
    (project, person): (Project, String),
    request: &Arc<Mutex<Asked>>,
) -> JoinHandle<()> {
    let request = Arc::clone(request);
    std::thread::spawn(move || {
        let (stage, said) = finished(child, said);
        let kept = Mine::of(&project, &person).since(&before);
        let mut request = request.lock().unwrap_or_else(PoisonError::into_inner);
        request.stage = stage;
        request.said = said;
        request.kept = kept;
    })
}
