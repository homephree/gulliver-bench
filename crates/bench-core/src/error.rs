//! Why the bench did not do what it was asked.

use serde::Serialize;
use ts_rs::TS;

/// Why a call to the bench failed.
///
/// The variant is the kind of failure, and it is what a program acts on: `gulliver-bench serve`
/// picks its HTTP status from it, and every way in that can sends its [`ErrorKind`] beside the
/// text. The text is for the person who asked, and says what to do next wherever there is
/// something to do. Nothing reads the text to find out what went wrong.
///
/// # Examples
///
/// ```
/// use bench_core::Error;
///
/// let error = Error::NotFound("the guide has no topic named `maps`.".into());
/// assert_eq!(error.to_string(), "the guide has no topic named `maps`.");
/// assert!(matches!(error, Error::NotFound(_)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The table of commands has no command of this name.
    #[error(
        "there is no command named {name}. The commands:\n{}",
        crate::commands::listed()
    )]
    NoSuchCommand {
        /// The name that was asked for.
        name: String,
    },

    /// The call is wrong in itself: an argument is missing, is not one the command takes, or has a
    /// value it cannot have. Asked again the same way, it fails the same way.
    #[error("{0}")]
    Invalid(String),

    /// What the call names is not there: a schema or a model, a thing in one, a view, a topic of
    /// the guide.
    #[error("{0}")]
    NotFound(String),

    /// The call asks for what the bench does not let be done: a file written outside the
    /// person's own changes, another person's changes read, a command that reaches beyond the
    /// open project asked for by an agent. Asked again the same way, it is refused the same way.
    #[error("{0}")]
    NotAllowed(String),

    /// The command is about the open project, and none is open.
    #[error(
        "no project is open. `open` opens one, `new-project` makes one, and the program opens \
         the one it is started on."
    )]
    NoProject,

    /// The project's own files stop the call: Gulliver cannot read the library, or the legend is
    /// missing or wrong. The call is sound, and works once the files are put right.
    #[error("{0}")]
    Project(String),

    /// The bench itself failed. This is a fault in the program, not in the call or the project.
    #[error("{0}")]
    Internal(String),
}

/// What kind of failure an error is, as one word: what a caller goes by, where the error's
/// sentence is for a person to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export_to = "answers.ts", rename_all = "kebab-case")]
pub enum ErrorKind {
    /// There is no command of that name.
    NoSuchCommand,
    /// The call is wrong in itself, and fails the same way if it is made again.
    Invalid,
    /// What the call names is not there.
    NotFound,
    /// The bench does not let that be done.
    NotAllowed,
    /// No project is open, and the command is about one.
    NoProject,
    /// The project's own files stop the call.
    Project,
    /// The bench itself failed.
    Internal,
}

/// An error as it is sent to whoever called: what kind it is, and why, in a sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Refused {
    /// What kind of failure it is.
    pub kind: ErrorKind,
    /// Why, and what to do next where there is something to do.
    pub error: String,
}

impl Error {
    /// Returns what kind of failure this is.
    pub fn kind(&self) -> ErrorKind {
        match self {
            Error::NoSuchCommand { .. } => ErrorKind::NoSuchCommand,
            Error::Invalid(_) => ErrorKind::Invalid,
            Error::NotFound(_) => ErrorKind::NotFound,
            Error::NotAllowed(_) => ErrorKind::NotAllowed,
            Error::NoProject => ErrorKind::NoProject,
            Error::Project(_) => ErrorKind::Project,
            Error::Internal(_) => ErrorKind::Internal,
        }
    }

    /// Returns the error as it is sent to whoever called.
    pub fn refused(&self) -> Refused {
        Refused {
            kind: self.kind(),
            error: self.to_string(),
        }
    }
}
