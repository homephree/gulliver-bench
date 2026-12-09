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
use bench_core::{Bench, Command, Error, commands, project};
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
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
    },
    /// A view as SVG, on standard output or into the file --out names.
    Render {
        /// The schema or model to show: schema:@id or model:@id.
        target: Target,
        /// The view's name, then what the view takes as a JSON object. Either can be left out.
        #[arg(value_name = "VIEW | ARGUMENTS", num_args = 0..=2)]
        words: Vec<Word>,
        /// Where to write the picture.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// The commands as tools for an agent, on standard input and output.
    Mcp {
        /// The project file, or the folder it is in.
        #[arg(value_name = "PROJECT")]
        project: Option<PathBuf>,
    },
    /// The window's page in a browser on this machine, for development.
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
    /// else by `--project`, else the one this folder is in.
    fn bench(&self, first_word: Option<PathBuf>) -> Result<Bench, Box<dyn std::error::Error>> {
        if first_word.is_some() && self.named.is_some() {
            return Err("name the project once: as the first word, or with --project.".into());
        }
        let named = first_word.or_else(|| self.named.clone());
        let Some(file) = named.or_else(around) else {
            return Err(
                "no project was named, and this folder is not in one. Name one with \
                        --project."
                    .into(),
            );
        };
        Ok(Bench::open(&file)?)
    }
}

/// The project file of the folder the program was started in, or of a folder above it.
fn around() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    here.ancestors()
        .map(|folder| folder.join(project::PROJECT_FILE))
        .find(|file| file.is_file())
}

/// Runs one command and prints its answer as JSON: `call NAME [ARGUMENTS]`.
fn call(common: &Common, command: Command, arguments: Option<Value>) -> Outcome {
    let bench = common.bench(None)?;
    let arguments = arguments.unwrap_or(Value::Null);
    let answer = bench.call(&common.person()?, command, &arguments)?;
    println!("{answer:#}");
    Ok(())
}

/// Writes a view as SVG: `render TARGET [VIEW] [ARGUMENTS]`. It is the `view` command, with the
/// picture taken out of its answer and written where the person says.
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
    let bench = common.bench(None)?;
    let answer = bench.call(&common.person()?, Command::View, &arguments)?;
    let Some(svg) = answer["svg"].as_str() else {
        let title = answer["title"].as_str().unwrap_or("this view");
        let wrong = format!(
            "{title} is a grid, not a picture, and has no SVG. `gulliver-bench call view` answers \
             it as rows and columns."
        );
        return Err(wrong.into());
    };
    match out {
        Some(file) => std::fs::write(file, svg)
            .map_err(|e| format!("{} could not be written: {e}", file.display()))?,
        None => print!("{svg}"),
    }
    Ok(())
}

/// What the window holds: the open project, if there is one, and who is at it.
struct Window {
    bench: Mutex<Option<Arc<Bench>>>,
    person: String,
}

/// Any command of the bench, for the person at the window. The page names it as text.
#[tauri::command(async)]
fn call_command(
    window: tauri::State<Window>,
    name: String,
    arguments: Value,
) -> Result<Value, String> {
    let bench = window
        .bench
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(bench) = bench else {
        return Err("no project is open".into());
    };
    let command: Command = name.parse().map_err(|error: Error| error.to_string())?;
    let started = std::time::Instant::now();
    let answer = bench.call(&window.person, command, &arguments);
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
    answer.map_err(|error| error.to_string())
}

/// Where the window keeps the one thing it remembers: the project it had open last.
fn remembered(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|folder| folder.join("last-project"))
}

/// Opens a project in the window, and remembers it for the next time the window is started.
fn open(app: &tauri::AppHandle, file: &Path) -> Result<(), String> {
    let bench = Bench::open(file).map_err(|error| error.to_string())?;
    *app.state::<Window>()
        .bench
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(bench));
    if let (Some(note), Ok(whole)) = (remembered(app), file.canonicalize()) {
        let _ = note.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(note, whole.display().to_string());
    }
    Ok(())
}

/// Asks the person for a project file and opens it. `false` if they chose none.
#[tauri::command]
async fn choose_project(app: tauri::AppHandle) -> Result<bool, String> {
    let Some(picked) = app
        .dialog()
        .file()
        .set_title("Open a project file")
        .add_filter("Project file (bench.yaml)", &["yaml", "yml"])
        .blocking_pick_file()
    else {
        return Ok(false);
    };
    let file = picked.into_path().map_err(|e| e.to_string())?;
    open(&app, &file).map(|()| true)
}

/// Opens the window, on the project asked for; else the project this folder is in; else the one
/// open last time.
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
        .manage(Window {
            bench: Mutex::new(None),
            person,
        })
        .setup(move |app| {
            let last = || {
                remembered(app.handle())
                    .and_then(|note| std::fs::read_to_string(note).ok())
                    .map(|text| PathBuf::from(text.trim()))
                    .filter(|file| file.is_file())
            };
            if let Some(file) = asked.clone().or_else(around).or_else(last)
                && let Err(problem) = open(app.handle(), &file)
            {
                eprintln!("{problem}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![call_command, choose_project])
        .run(tauri::generate_context!())
        .map_err(|e| format!("the window could not be opened: {e}"))?;
    Ok(())
}

/// Reads the command line. `--help` ends with the bench's commands, which `call` takes by name.
fn command_line() -> Cli {
    let commands = format!("The commands, for `call`:\n{}", commands::listed());
    let matches = Cli::command().after_help(commands).get_matches();
    Cli::from_arg_matches(&matches).unwrap_or_else(|problem| problem.exit())
}

fn main() {
    let Cli {
        form,
        project,
        common,
    } = command_line();
    let outcome = match form {
        None => window(&common, project),
        Some(Form::Call { name, arguments }) => call(&common, name, arguments),
        Some(Form::Render { target, words, out }) => {
            render(&common, &target, words, out.as_deref())
        }
        Some(Form::Mcp { project }) => common
            .bench(project)
            .and_then(|bench| Ok(mcp::serve(bench, &common.person()?)?)),
        Some(Form::Serve { project, port }) => common
            .bench(project)
            .and_then(|bench| Ok(serve::serve(bench, &common.person()?, port)?)),
    };
    if let Err(problem) = outcome {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}
