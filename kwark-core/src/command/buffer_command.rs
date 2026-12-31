use kwark_buffer::Buffer;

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
    fn handle(&self, buf: &mut Self::Buffer, state: &mut S) -> CommandResult;
}

/// Runs a command on the active buffer
pub struct OnBuffer<C>(pub C);

impl<C> From<C> for OnBuffer<C> {
    fn from(value: C) -> Self {
        Self(value)
    }
}

impl<S, C: BufferCommand<S>> Command<S> for OnBuffer<C> {
    fn handle(&self, context: &mut Context, state: &mut S) -> CommandResult {
        let Some(active) = &context.active_key else {
            return CommandResult::NoOp;
        };
        let Some(buf) = context.buffers.get_mut(active) else {
            return CommandResult::NoOp;
        };

        (&self.0 as &dyn BufferCommand<S, Buffer = C::Buffer>).handle(buf, state)
    }
}
