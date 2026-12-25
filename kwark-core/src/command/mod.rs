//! Commands are the systems that modify the `Editor` of kwark.
//!
//! Commands can also be written as simple text when registered to do so.
//! This enables commands to be keybindings and others that are defined outside of rust.

mod result;
pub use result::*;

mod buffer_command;
pub use buffer_command::*;

mod registry;
pub use registry::*;

use crate::Context;

/// A command that supports retrieving some action to the editor
pub trait Command<S> {
    /// Handle the command with the given buffer storage, context, and state.
    ///
    /// Returns `true` if the command applied something, and `false` otherwise
    fn handle(&mut self, context: &mut Context, state: &mut S) -> CommandResult;
}
