//! Gulliver Bench's core (DESIGN.md §8). Everything that knows anything is here: the project file,
//! the library read through Gulliver, the views and what a selected thing says, the one table of
//! commands, and the guide. The window, the command line and the agent all reach
//! it the same way: `Bench::call`, with who is asking, a [`Command`] and its arguments.

pub mod adopt;
pub mod ask;
pub mod change;
pub mod check;
pub mod commands;
pub mod compact;
pub mod compare;
pub mod digest;
mod error;
pub mod files;
pub mod find;
pub mod guide;
mod kernel;
mod layers;
pub mod legend;
pub mod library;
pub mod offers;
pub mod project;
pub mod proof;
pub mod query;
pub mod saved;
pub mod setup;
pub mod share;
pub mod skills;
pub mod tested;
pub mod texts;
pub mod thing;
pub mod variant;
pub mod views;

pub use commands::{Command, Part, Reach};
pub use error::{Error, ErrorKind, Refused};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// Where a call's answer goes.
enum Answer {
    /// Whole, when it is ready.
    Whole(mpsc::Sender<Result<Value, Error>>),
    /// In parts, each as it is ready. A call that fails sends its error and nothing else.
    InParts(mpsc::Sender<Result<Part, Error>>),
}

/// One call waiting for its answer.
struct Job {
    person: String,
    command: Command,
    arguments: Value,
    answer: Answer,
}

impl Job {
    /// Runs the call and sends its answer where it is waited for. If no one is waiting any
    /// more, what is sent is dropped.
    fn run(self, desk: &mut Option<commands::Desk>) {
        let (person, command, arguments) = (&self.person, self.command, &self.arguments);
        match self.answer {
            Answer::Whole(answer) => {
                let _ = answer.send(commands::call(desk, person, command, arguments));
            }
            Answer::InParts(parts) => {
                let mut send = |part: Part| {
                    let _ = parts.send(Ok(part));
                };
                if let Err(problem) =
                    commands::call_in_parts(desk, person, command, arguments, &mut send)
                {
                    let _ = parts.send(Err(problem));
                }
            }
        }
    }
}

/// The bench, on an open project or on none yet. One thread owns the project and every workspace Gulliver has loaded for it; a call is a
/// message to that thread. So a `Bench` can be held by a window, a server or a test and called from
/// any thread.
pub struct Bench {
    jobs: mpsc::Sender<Job>,
}

impl Bench {
    /// Opens the project a project file (or the directory holding one) describes.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no project file there, [`Error::Project`] when the file
    /// or the library it names cannot be read, and [`Error::Internal`] when the bench's own thread
    /// cannot be started.
    pub fn open(project_file: &Path) -> Result<Bench, Error> {
        Bench::start(Some(project_file.to_path_buf()))
    }

    /// Starts a bench with no project open. `survey`, `new-project`, `open` and `commands` can be
    /// called; every other command says that no project is open, until one is.
    ///
    /// # Errors
    ///
    /// [`Error::Internal`] when the bench's own thread cannot be started.
    pub fn empty() -> Result<Bench, Error> {
        Bench::start(None)
    }

    /// Starts the bench's thread, on a project or on none.
    fn start(project_file: Option<PathBuf>) -> Result<Bench, Error> {
        let (jobs, waiting) = mpsc::channel::<Job>();
        let (opened, said) = mpsc::channel();
        std::thread::Builder::new()
            .name("bench".into())
            .spawn(move || {
                let mut desk = match project_file.map(|file| commands::Desk::open(&file)) {
                    Some(Err(problem)) => {
                        let _ = opened.send(Err(problem));
                        return;
                    }
                    Some(Ok(desk)) => Some(desk),
                    None => None,
                };
                let _ = opened.send(Ok(()));
                for job in waiting {
                    job.run(&mut desk);
                }
            })
            .map_err(|e| Error::Internal(format!("the bench could not start: {e}")))?;
        said.recv()
            .map_err(|_| stopped("while opening the project"))??;
        Ok(Bench { jobs })
    }

    /// Runs a command for one person, and gives its answer as JSON.
    ///
    /// A way in that is handed the command's name as text reads it first, with
    /// `name.parse::<Command>()`, which fails with [`Error::NoSuchCommand`].
    ///
    /// # Errors
    ///
    /// As [`commands::call`], and [`Error::Internal`] when the bench's thread has stopped.
    pub fn call(&self, person: &str, command: Command, arguments: &Value) -> Result<Value, Error> {
        let (answer, said) = mpsc::channel();
        self.jobs
            .send(Job {
                person: person.to_string(),
                command,
                arguments: arguments.clone(),
                answer: Answer::Whole(answer),
            })
            .map_err(|_| stopped("before it was asked"))?;
        said.recv().map_err(|_| stopped("before it answered"))?
    }

    /// Runs a command for one person, and gives its answer in parts, each as the bench has it
    /// ready: see [`Part`]. A text is given section by section, in reading order; any other
    /// answer is one part. A call the bench refuses gives its error as the only item.
    ///
    /// # Errors
    ///
    /// [`Error::Internal`] when the bench's thread has stopped.
    pub fn call_in_parts(
        &self,
        person: &str,
        command: Command,
        arguments: &Value,
    ) -> Result<impl Iterator<Item = Result<Part, Error>> + use<>, Error> {
        let (answer, said) = mpsc::channel();
        self.jobs
            .send(Job {
                person: person.to_string(),
                command,
                arguments: arguments.clone(),
                answer: Answer::InParts(answer),
            })
            .map_err(|_| stopped("before it was asked"))?;
        Ok(said.into_iter())
    }
}

/// Makes the error for a bench whose thread is gone, saying when that was found.
fn stopped(when: &str) -> Error {
    Error::Internal(format!("the bench stopped {when}"))
}
