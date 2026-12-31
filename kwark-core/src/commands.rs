//! Helpful commands for interacting with the editor

use crate::command::{Command, CommandResult};

/// Quits the editor
pub struct Quit;

impl<S> Command<S> for Quit {
    fn handle(&self, context: &mut crate::Context, _state: &mut S) -> CommandResult {
        context.running = false;
        CommandResult::Success
    }
}
