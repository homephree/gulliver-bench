//! Gulliver Bench, the one program (DESIGN.md §8). With no word after its name it is the window;
//! with `call`, `render`, `mcp` or `serve` it is the same commands without one. Every way in ends
//! at `Bench::call`, with who is asking.
//!
//! The command line is read by `clap`, from [`Cli`]: each form is a variant of [`Form`], and what
//! `--help` says is the comments on them.
//!
//! Who is asking is settled here, by the program, and handed to every call: `--as NAME`, else the
//! name this machine knows the person by. No command works that out for itself.

mod mcp;
mod serve;

use bench_core::library::Target;
use bench_core::texts::written;
use bench_core::views::{Shown, Text};
use bench_core::{Bench, Command, Error, Part, Refused, commands, project};
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

/// Gulliver Bench: schemas and models, looked at and changed in variants.
///
/// With no form it is the window, on the project named, or the project this folder is in, or the
/// one it had open last.
#[derive(Parser)]
#[command(name = "gulliver-bench", version)]
struct Cli {
    #[command(subcommand)]
    form: Option<Form>,

    /// The project file, or the folder it is in, for the window to open.
    #[arg(value_name = "PROJECT")]
    project: Option<PathBuf>,

    #[command(flatten)]
    common: Common,
}

/// What every form of the program takes.
#[derive(Args)]
struct Common {
    /// The project file, or the folder it is in. Without it, the project this folder is in.
    #[arg(long = "project", global = true, value_name = "FILE")]
    named: Option<PathBuf>,

    /// Who is asking: their changes are kept in a folder under this name. Without it, the name
    /// this machine knows them by.
    #[arg(long = "as", global = true, value_name = "NAME")]
    person: Option<String>,
}

/// A form of the program that has no window.
#[derive(Subcommand)]
enum Form {
    /// One command, answered as JSON.
    Call {
        /// The command's name.
        name: Command,
        /// What the command takes, as a JSON object: '{"target": "model:@id"}'.
        #[arg(value_parser = json_object)]
        arguments: Option<Value>,
        /// Print the answer in parts, each a line of JSON, as the bench has it ready: a text
        /// comes section by section.
        #[arg(long)]
        parts: bool,
    },
    /// A view as SVG, or as Markdown when it is words, on standard output or into the file --out
    /// names.
    Render {
        /// The schema or model to show: schema:@id or model:@id.
        target: Target,
        /// The view's name, then what the view takes as a JSON object. Either can be left out.
        #[arg(value_name = "VIEW | ARGUMENTS", num_args = 0..=2)]
        words: Vec<Word>,
        /// Where to write the picture or the words.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// The commands as tools for an agent, on standard input and output.
    Mcp {
        /// The project file, or the folder it is in.
        #[arg(value_name = "PROJECT")]
        project: Option<PathBuf>,
    },
    /// The window's page in a browser on this machine.
    Serve {
        /// The project file, or the folder it is in.
        #[arg(value_name = "PROJECT")]
        project: Option<PathBuf>,
        /// Where to listen on this machine.
        #[arg(long, value_name = "N", default_value_t = 8796)]
        port: u16,
    },
}

/// A word after `render`'s target: a view's name, or what the view takes.
#[derive(Clone)]
enum Word {
    View(String),
    Arguments(Value),
}

impl FromStr for Word {
    type Err = String;

    /// Reads a word as a JSON object if it begins as one, and as a view's name otherwise.
    fn from_str(word: &str) -> Result<Word, String> {
        if word.starts_with('{') {
            json_object(word).map(Word::Arguments)
        } else {
            Ok(Word::View(word.to_string()))
        }
    }
}

/// Reads a command's arguments from the command line: a JSON object.
fn json_object(text: &str) -> Result<Value, String> {
    match serde_json::from_str(text) {
        Ok(object @ Value::Object(_)) => Ok(object),
        Ok(_) => {
            Err("a command's arguments are a JSON object: '{\"target\": \"model:@id\"}'".into())
        }
        Err(problem) => Err(format!(
            "this is not JSON ({problem}). Write the arguments as an object: '{{\"target\": \
             \"model:@id\"}}'"
        )),
    }
}

/// How one form of the program ends: done, or with what to tell whoever started it.
type Outcome = Result<(), Box<dyn std::error::Error>>;

/// Writes an answer on standard output. `print!` would panic where the reader has stopped
/// reading, as `head` does; this says so, and `main` ends quietly on it.
fn say(answer: impl std::fmt::Display) -> Outcome {
    Ok(write!(std::io::stdout().lock(), "{answer}")?)
}

/// Returns whether a form ended because whatever read its answer stopped reading.
fn reader_left(problem: &(dyn std::error::Error + 'static)) -> bool {
    let unwritten = problem.downcast_ref::<std::io::Error>();
    unwritten.is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe)
}

impl Common {
    /// Settles who is asking: `--as`, else this machine's name for them, made fit to be a
    /// folder's name.
    fn person(&self) -> Result<String, Error> {
        if let Some(name) = &self.person {
            return project::person(name).map(str::to_string);
        }
        let found = std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_default();
        let fit = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
        let name: String = found
            .trim()
            .chars()
            .map(|c| if fit(c) { c } else { '-' })
            .collect();
        let name = name.trim_start_matches('.');
        Ok(if name.is_empty() { "me" } else { name }.to_string())
    }

    /// Opens the project a form without a window is asked for: the one named as its first word,
    /// else by `--project`, else the one this folder is in. With none of those the bench starts
    /// with no project open, and a command that is about one says so.
    fn bench(&self, first_word: Option<PathBuf>) -> Result<Bench, Box<dyn std::error::Error>> {
        if first_word.is_some() && self.named.is_some() {
            return Err("name the project once: as the first word, or with --project.".into());
        }
        let named = first_word.or_else(|| self.named.clone());
        Ok(match named.or_else(around) {
            Some(file) => Bench::open(&file)?,
            None => Bench::empty()?,
        })
    }
}

/// The project file of the folder the program was started in, or of a folder above it.
fn around() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    here.ancestors()
        .map(|folder| folder.join(project::PROJECT_FILE))
        .find(|file| file.is_file())
}

/// Runs one command and prints its answer as JSON: `call NAME [ARGUMENTS]`. A call the bench
/// refuses is JSON too, on standard error: its kind, and why.
fn call(common: &Common, command: Command, arguments: Option<Value>) -> Outcome {
    let bench = common.bench(None)?;
    let arguments = arguments.unwrap_or(Value::Null);
    match bench.call(&common.person()?, command, &arguments) {
        Ok(answer) => say(format_args!("{answer:#}\n"))?,
        // A refusal is JSON as an answer is, with its kind: what `serve` sends.
        Err(problem) => return Err(format!("{:#}", serde_json::json!(problem.refused())).into()),
    }
    Ok(())
}

/// Runs one command and prints its answer in parts, each a line of JSON, as the bench has it
/// ready: `call NAME [ARGUMENTS] --parts`.
fn call_in_parts(common: &Common, command: Command, arguments: Option<Value>) -> Outcome {
    let bench = common.bench(None)?;
    let arguments = arguments.unwrap_or(Value::Null);
    for part in bench.call_in_parts(&common.person()?, command, &arguments)? {
        match part {
            Ok(part) => say(format_args!("{}\n", serde_json::json!(part)))?,
            Err(problem) => {
                return Err(format!("{:#}", serde_json::json!(problem.refused())).into());
            }
        }
    }
    Ok(())
}

/// What `render` writes of a view.
enum Rendered {
    /// A picture, as SVG.
    Svg(String),
    /// Words, as Markdown.
    Markdown(String),
}

impl Rendered {
    /// Gathers a view's answer from its parts: the picture of a view that is one, or the words
    /// of a view that is words, section by section.
    fn of(
        target: &Target,
        parts: impl Iterator<Item = Result<Part, Error>>,
    ) -> Result<Rendered, Error> {
        let mut text: Option<Text> = None;
        for part in parts {
            match part? {
                Part::Whole { answer } => return Rendered::picture(&answer),
                Part::Begin { answer } => {
                    if let Shown::Words(begun) = *answer {
                        text = Some(begun);
                    }
                }
                Part::Section { section } => {
                    if let Some(text) = &mut text {
                        text.sections.push(section);
                    }
                }
                Part::End => {}
            }
        }
        let text = text.ok_or_else(|| Error::Internal("the view answered nothing".to_string()))?;
        Ok(Rendered::Markdown(written::markdown(target, &text)))
    }

    /// Takes the picture out of a view's answer.
    fn picture(answer: &Value) -> Result<Rendered, Error> {
        let svg = answer["svg"].as_str().ok_or_else(|| {
            let title = answer["title"].as_str().unwrap_or("this view");
            if let Some(over) = answer["over"]["says"].as_str() {
                return Error::Invalid(format!(
                    "{title}: {over} To have `render` draw all of it, add '{{\"shut\": []}}'."
                ));
            }
            Error::Invalid(format!(
                "{title} is neither a picture nor a text, and `render` writes those. \
                 `gulliver-bench call view` answers it."
            ))
        })?;
        Ok(Rendered::Svg(svg.to_string()))
    }
}

/// Writes a view: `render TARGET [VIEW] [ARGUMENTS]`. It is the `view` command, with the picture
/// taken out of its answer, or its words written as Markdown, and put where the person says.
fn render(common: &Common, target: &Target, words: Vec<Word>, out: Option<&Path>) -> Outcome {
    let mut arguments = serde_json::json!({});
    let mut view = None;
    for word in words {
        match word {
            Word::Arguments(given) => arguments = given,
            Word::View(name) => view = Some(name),
        }
    }
    arguments["target"] = Value::from(target.to_string());
    if let Some(view) = view {
        arguments["view"] = Value::from(view);
    }
    let (bench, person) = (common.bench(None)?, common.person()?);
    if arguments.get("view").is_none() && arguments.get("saved").is_none() {
        arguments["view"] = first_picture(&bench, &person, target)?;
    }
    let parts = bench.call_in_parts(&person, Command::View, &arguments)?;
    let (Rendered::Svg(written) | Rendered::Markdown(written)) = Rendered::of(target, parts)?;
    match out {
        Some(file) => std::fs::write(file, written)
            .map_err(|e| format!("{} could not be written: {e}", file.display()))?,
        None => say(written)?,
    }
    Ok(())
}

/// Finds the view `render` draws when none is named: the first of the target's views that is a
/// picture, as `views` lists them.
fn first_picture(bench: &Bench, person: &str, target: &Target) -> Result<Value, Error> {
    let asked = serde_json::json!({ "target": target.to_string() });
    let catalogue = bench.call(person, Command::Views, &asked)?;
    let views = catalogue["views"].as_array().into_iter().flatten();
    let mut pictures = views.filter(|view| view["form"] == "picture");
    Ok(pictures
        .next()
        .map_or(Value::Null, |view| view["name"].clone()))
}

/// What the window holds: the bench, on a project or on none yet, and who is at it.
struct Window {
    bench: Bench,
    person: String,
}

/// Any command of the bench, for the person at the window. The page names it as text.
#[tauri::command(async)]
fn call_command(
    app: tauri::AppHandle,
    window: tauri::State<Window>,
    name: String,
    arguments: Value,
) -> Result<Value, Refused> {
    let command: Command = name.parse().map_err(|error: Error| error.refused())?;
    let started = std::time::Instant::now();
    let answer = window.bench.call(&window.person, command, &arguments);
    // What the window asked for, on standard error: a way to see it working from where it was
    // started. The page asks for the stamp every few seconds, which would fill the log.
    if command != Command::Stamp {
        eprintln!(
            "{command}: {} in {:.0?}",
            if answer.is_ok() {
                "answered"
            } else {
                "refused"
            },
            started.elapsed()
        );
    }
    if let Ok(answer) = &answer {
        remember(&app, command, answer);
    }
    answer.map_err(|error| error.refused())
}

/// Any command of the bench, answered in parts: each part is sent to the page as the bench has
/// it ready, so a text is drawn section by section.
#[tauri::command(async)]
fn call_in_parts_command(
    window: tauri::State<Window>,
    name: String,
    arguments: Value,
    parts: tauri::ipc::Channel<Part>,
) -> Result<(), Refused> {
    let command: Command = name.parse().map_err(|error: Error| error.refused())?;
    let answered = window
        .bench
        .call_in_parts(&window.person, command, &arguments);
    for part in answered.map_err(|error| error.refused())? {
        // A page that has gone away is not waiting for the rest.
        if parts.send(part.map_err(|error| error.refused())?).is_err() {
            break;
        }
    }
    Ok(())
}

/// Where the window keeps the one thing it remembers: the project it had open last.
fn remembered(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|folder| folder.join("last-project"))
}

/// Remembers the project a command has just opened, for the next time the window is started.
/// `open` answers the project, and `new-project` answers it as `project`.
fn remember(app: &tauri::AppHandle, command: Command, answer: &Value) {
    let project = match command {
        Command::Open => answer,
        Command::NewProject => &answer["project"],
        _ => return,
    };
    if let (Some(note), Some(file)) = (remembered(app), project["file"].as_str()) {
        let _ = note.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(note, file);
    }
}

/// What the person is asked to choose from the computer's files.
#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Choose {
    /// A project file, to open.
    Project,
    /// A folder, to make a project of.
    Folder,
}

/// Asks the person for a project file or a folder, and gives its path in full. Nothing if they
/// chose none. The page then asks the bench to open it or to look at it.
#[tauri::command]
async fn choose(app: tauri::AppHandle, what: Choose) -> Result<Option<String>, String> {
    let dialog = app.dialog().file();
    let picked = match what {
        Choose::Project => dialog
            .set_title("Open a project file")
            .add_filter("Project file (bench.yaml)", &["yaml", "yml"])
            .blocking_pick_file(),
        Choose::Folder => dialog
            .set_title("Choose a folder to make a project of")
            .blocking_pick_folder(),
    };
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    Ok(Some(path.display().to_string()))
}

/// Asks the person where to keep a picture, and writes it there. `false` if they chose nowhere.
#[tauri::command]
async fn save_picture(app: tauri::AppHandle, name: String, svg: String) -> Result<bool, String> {
    let dialog = app.dialog().file().set_title("Save the picture");
    let asked = dialog
        .set_file_name(name)
        .add_filter("SVG picture", &["svg"]);
    let Some(picked) = asked.blocking_save_file() else {
        return Ok(false);
    };
    let file = picked.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&file, svg)
        .map(|()| true)
        .map_err(|e| format!("{} could not be written: {e}", file.display()))
}

/// Opens the window, on the project asked for; else the project this folder is in; else the one
/// open last time; else on none, and the page offers to open or make one.
fn window(common: &Common, asked: Option<PathBuf>) -> Outcome {
    let asked = asked.or_else(|| common.named.clone());
    if let Some(file) = asked.as_ref().filter(|file| !file.exists()) {
        let wrong = format!(
            "there is no project at `{}`. Name a project file or the folder it is in; or one of \
             the forms call, render, mcp and serve. `gulliver-bench --help` says how.",
            file.display()
        );
        return Err(wrong.into());
    }
    let person = common.person()?;
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            let last = || {
                remembered(app.handle())
                    .and_then(|note| std::fs::read_to_string(note).ok())
                    .map(|text| PathBuf::from(text.trim()))
                    .filter(|file| file.is_file())
            };
            let found = asked.clone().or_else(around).or_else(last);
            let opened = found.map(|file| Bench::open(&file));
            let bench = match opened {
                Some(Ok(bench)) => bench,
                Some(Err(problem)) => {
                    eprintln!("{problem}");
                    Bench::empty()?
                }
                None => Bench::empty()?,
            };
            app.manage(Window { bench, person });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            call_command,
            call_in_parts_command,
            choose,
            save_picture
        ])
        .run(page())
        .map_err(|e| format!("the window could not be opened: {e}"))?;
    Ok(())
}

/// Reads the command line. `--help` ends with the bench's commands, which `call` takes by name.
fn command_line() -> Cli {
    let commands = format!("The commands, for `call`:\n{}", commands::listed());
    let matches = Cli::command().after_help(commands).get_matches();
    Cli::from_arg_matches(&matches).unwrap_or_else(|problem| problem.exit())
}

/// Returns what Tauri compiled into this program: the window's configuration, and the page,
/// which the window shows and `serve` gives a browser.
fn page() -> tauri::Context {
    tauri::generate_context!()
}

fn main() {
    let Cli {
        form,
        project,
        common,
    } = command_line();
    let outcome = match form {
        None => window(&common, project),
        Some(Form::Call {
            name,
            arguments,
            parts: false,
        }) => call(&common, name, arguments),
        Some(Form::Call {
            name,
            arguments,
            parts: true,
        }) => call_in_parts(&common, name, arguments),
        Some(Form::Render { target, words, out }) => {
            render(&common, &target, words, out.as_deref())
        }
        Some(Form::Mcp { project }) => common
            .bench(project)
            .and_then(|bench| Ok(mcp::serve(bench, &common.person()?)?)),
        Some(Form::Serve { project, port }) => common.bench(project).and_then(|bench| {
            let page = serve::Page::of(page());
            Ok(serve::serve(bench, &common.person()?, port, page)?)
        }),
    };
    if let Err(problem) = outcome
        && !reader_left(problem.as_ref())
    {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}
