//! Contains Types and implementations to interact with text-buffers as commands

use kwark_core::command::{BufferCommand, CommandResult};

use crate::TextBuffer;

/// Insert text at the given position
pub struct Insert {
    /// The char index to begin insertion at
    pub pos: usize,
    /// The text to insert
    pub text: String,
}

impl<S> BufferCommand<S> for Insert {
    type Buffer = TextBuffer;

    fn handle(&self, buf: &mut Self::Buffer, _state: &mut S) -> CommandResult {
        if buf.insert(self.pos, &self.text) {
            CommandResult::Success
        } else {
            CommandResult::NoOp
        }
    }
}
