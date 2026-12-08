//! Gulliver Bench, the one program (DESIGN.md §8). With no word after its name it is the window;
//! with `call`, `render`, `mcp` or `serve` it is the same commands without one. Every way in ends
//! at `Bench::call`, with who is asking.
//!
//! Who is asking is settled here, by the program, and handed to every call: `--as NAME`, else the
//! name this machine knows the person by. No command works that out for itself.

mod serve;

use bench_core::{Bench, Command, Error, commands, project};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

const HELP: &str = "Gulliver Bench: schemas and models, looked at and changed in variants.

  gulliver-bench                          the window, on the project this folder is in, or the last one opened
  gulliver-bench path/to/bench.yaml       the window, on that project
  gulliver-bench call NAME [ARGUMENTS]    one command, answered as JSON; ARGUMENTS is a JSON object
  gulliver-bench render TARGET [VIEW] [ARGUMENTS]
                                          a view as SVG, on standard output, or into the file --out names
  gulliver-bench mcp [bench.yaml]         the commands as tools for an agent, on standard input and output
  gulliver-bench serve [bench.yaml]       the window's page in a browser on this machine, for development
  gulliver-bench help                     this

  --project FILE   the project file, or the folder it is in (for call and render; mcp and serve take it as their first word too)
  --out FILE       where render writes the picture
  --as NAME        who is asking: their changes are kept in a folder under this name
  --port N         where serve listens on this machine (8796)
";

/// How one form of the program ends: done, or with what to tell whoever started it.
type Outcome = Result<(), Box<dyn std::error::Error>>;

/// The word after a flag.
fn value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|at| args.get(at + 1))
        .cloned()
}

/// Who is asking: `--as`, else this machine's name for them, made fit to be a folder's name.
fn who(args: &[String]) -> Result<String, Error> {
    if let Some(name) = value(args, "--as") {
        return project::person(&name).map(str::to_string);
    }
    let found = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let fit: String = found
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let fit = fit.trim_start_matches('.').to_string();
    Ok(if fit.is_empty() {
        "me".to_string()
    } else {
        fit
    })
}

/// The project file of the folder the program was started in, or of a folder above it.
fn around() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    here.ancestors()
        .map(|folder| folder.join(project::PROJECT_FILE))
        .find(|file| file.is_file())
}

/// The project a headless form is asked for: named first, or by `--project`, or the one around.
fn named(args: &[String], first: bool) -> Result<PathBuf, String> {
    let positional = if first {
        args.first().filter(|word| !word.starts_with("--")).cloned()
    } else {
        None
    };
    positional
        .or_else(|| value(args, "--project"))
        .map(PathBuf::from)
        .or_else(around)
        .ok_or_else(|| format!("no project was named, and this folder is not in one.\n\n{HELP}"))
}

fn call(args: &[String]) -> Outcome {
    let Some(name) = args.first() else {
        let wrong = format!(
            "call needs a command's name. The commands:\n{}",
            commands::listed()
        );
        return Err(wrong.into());
    };
    let arguments: Value = match args.get(1).filter(|word| !word.starts_with("--")) {
        Some(text) => serde_json::from_str(text).map_err(|e| {
            format!(
                "the arguments are not JSON ({e}). Write them as an object: '{{\"target\": \
                 \"model:@id\"}}'"
            )
        })?,
        None => Value::Null,
    };
    let command: Command = name.parse()?;
    let bench = Bench::open(&named(args, false)?)?;
    let answer = bench.call(&who(args)?, command, &arguments)?;
    println!("{}", serde_json::to_string_pretty(&answer)?);
    Ok(())
}

/// A view as SVG: `render TARGET [VIEW] [ARGUMENTS]`. It is the `view` command, with the picture
/// taken out of its answer and written where the person says.
fn render(args: &[String]) -> Outcome {
    // The words that are not flags or what a flag takes.
    let mut words = Vec::new();
    let mut at = 0;
    while let Some(word) = args.get(at) {
        if word.starts_with("--") {
            at += 2;
        } else {
            words.push(word.as_str());
            at += 1;
        }
    }
    let Some(target) = words.first() else {
        return Err(
            "render needs a target: a schema or a model, as `schema:@id` or `model:@id`. Then, if \
             you like, a view's name and its arguments.\n\n  gulliver-bench render \
             model:@corner-clinic flow --out flow.svg"
                .into(),
        );
    };
    let mut arguments = match words.iter().skip(1).find(|word| word.starts_with('{')) {
        Some(text) => serde_json::from_str(text).map_err(|e| {
            format!(
                "the arguments are not JSON ({e}). Write them as an object: '{{\"focus\": \
                 \"Service\"}}'"
            )
        })?,
        None => serde_json::json!({}),
    };
    arguments["target"] = Value::from(*target);
    if let Some(view) = words.iter().skip(1).find(|word| !word.starts_with('{')) {
        arguments["view"] = Value::from(*view);
    }
    let bench = Bench::open(&named(args, false)?)?;
    let answer = bench.call(&who(args)?, Command::View, &arguments)?;
    let Some(svg) = answer["svg"].as_str() else {
        let wrong = format!(
            "{} is a grid, not a picture, and has no SVG. `gulliver-bench call view` answers it as \
             rows and columns.",
            answer["title"].as_str().unwrap_or("this view")
        );
        return Err(wrong.into());
    };
    match value(args, "--out") {
        Some(file) => {
            std::fs::write(&file, svg).map_err(|e| format!("{file} could not be written: {e}"))?
        }
        None => print!("{svg}"),
    }
    Ok(())
}

/// The commands as tools for an agent, on standard input and output: `mcp [bench.yaml]`.
fn agent(args: &[String]) -> Outcome {
    let bench = Bench::open(&named(args, true)?)?;
    bench_core::mcp::serve(&bench, &who(args)?)?;
    Ok(())
}

/// The port `serve` listens on when `--port` names none.
const PORT: u16 = 8796;

/// The page in a browser on this machine: `serve [bench.yaml] [--port N]`.
fn serve_page(args: &[String]) -> Outcome {
    let bench = Bench::open(&named(args, true)?)?;
    let port = match value(args, "--port") {
        Some(port) => port
            .parse()
            .map_err(|_| format!("--port takes a port's number, and `{port}` is not one"))?,
        None => PORT,
    };
    serve::serve(bench, &who(args)?, port)?;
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

fn window(args: &[String]) -> Outcome {
    let person = who(args)?;
    let asked = args
        .first()
        .filter(|word| !word.starts_with("--"))
        .map(PathBuf::from);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Window {
            bench: Mutex::new(None),
            person,
        })
        .setup(move |app| {
            // What was asked for; else the project this folder is in; else the one open last time.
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let outcome = match args.first().map(String::as_str) {
        Some("help" | "--help" | "-h") => {
            println!("{HELP}\nThe commands:\n{}", commands::listed());
            Ok(())
        }
        Some("call") => call(rest),
        Some("render") => render(rest),
        Some("mcp") => agent(rest),
        Some("serve") => serve_page(rest),
        _ => window(&args),
    };
    if let Err(problem) = outcome {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}
