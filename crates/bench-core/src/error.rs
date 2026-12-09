//! Why the bench did not do what it was asked.

/// Why a call to the bench failed.
///
/// The variant is the kind of failure, and it is what a program acts on: `gulliver-bench serve`
/// picks its HTTP status from it. The text is for the person who asked, and says what to do next
/// wherever there is something to do. Nothing reads the text to find out what went wrong.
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

    /// The project's own files stop the call: Gulliver cannot read the library, or the legend is
    /// missing or wrong. The call is sound, and works once the files are put right.
    #[error("{0}")]
    Project(String),

    /// The bench itself failed. This is a fault in the program, not in the call or the project.
    #[error("{0}")]
    Internal(String),
}
