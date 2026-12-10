//! Gulliver Bench's core (DESIGN.md §8). Everything that knows anything is here: the project file,
//! the library read through Gulliver, the views and what a selected thing says, the one table of
//! commands, and the guide. The window, the command line and the agent all reach
//! it the same way: `Bench::call`, with who is asking, a [`Command`] and its arguments.

pub mod change;
pub mod check;
pub mod commands;
mod error;
pub mod guide;
mod kernel;
pub mod legend;
pub mod library;
pub mod offers;
pub mod project;
pub mod thing;
pub mod variant;
pub mod views;

pub use commands::Command;
pub use error::Error;
use serde_json::Value;
use std::path::Path;
use std::sync::mpsc;

/// One call waiting for its answer.
struct Job {
    person: String,
    command: Command,
    arguments: Value,
    answer: mpsc::Sender<Result<Value, Error>>,
}

/// An open project. One thread owns it and every workspace Gulliver has loaded for it; a call is a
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
        let (jobs, waiting) = mpsc::channel::<Job>();
        let (opened, said) = mpsc::channel();
        let path = project_file.to_path_buf();
        std::thread::Builder::new()
            .name("bench".into())
            .spawn(move || {
                let mut desk = match commands::Desk::open(&path) {
                    Ok(desk) => {
                        let _ = opened.send(Ok(()));
                        desk
                    }
                    Err(problem) => {
                        let _ = opened.send(Err(problem));
                        return;
                    }
                };
                for job in waiting {
                    let _ = job.answer.send(commands::call(
                        &mut desk,
                        &job.person,
                        job.command,
                        &job.arguments,
                    ));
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
                answer,
            })
            .map_err(|_| stopped("before it was asked"))?;
        said.recv().map_err(|_| stopped("before it answered"))?
    }
}

/// Makes the error for a bench whose thread is gone, saying when that was found.
fn stopped(when: &str) -> Error {
    Error::Internal(format!("the bench stopped {when}"))
}
