use kwark_buffer::{Buffer, BufferKey};

use crate::{
    Context,
    command::{Command, CommandResult},
};

/// A command that specifically acts on the **active** buffer within the editor.
pub trait BufferCommand<S> {
    /// The buffer type that we handle this command on.
    type Buffer: Buffer;

    /// Handle the command with the given active buffer of type `B`,
    /// the editor's context, and the editor's state
    fn handle(&mut self, buf: &mut Self::Buffer, state: &mut S) -> CommandResult;
}

impl<S, C: BufferCommand<S>> Command<S> for C {
    fn handle(&mut self, context: &mut Context, state: &mut S) -> CommandResult {
        let Some(active) = &context.active_key else {
            return CommandResult::NoOp;
        };
        let Some(buf) = context
            .buffers
            .get_mut(&BufferKey::new::<C::Buffer>(active))
        else {
            return CommandResult::NoOp;
        };

        self.handle(buf, state)
    }
}
