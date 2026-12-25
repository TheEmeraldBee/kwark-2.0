use std::error::Error;

/// The result of running a single command
pub enum CommandResult {
    /// The command succeded in applying.
    Success,
    /// The command didn't apply anything.
    NoOp,
    /// The command found an error that needs to be addressed.
    Failure(Box<dyn Error>),
}
