//! This is the core library for kwark, handling the earliest points of the editor that users will probably want
//!
//! This contains Plugins, the Editor type, and everything needed to "complete" an editor **without** an actual UI

use kwark_buffer::{BufferKey, BufferStorage};
use kwark_input::InputState;

use crate::{
    command::{Command, CommandResult},
    state::State,
};

pub mod command;
pub mod commands;

/// Contains code required to extend user-defined states with your own types
pub mod plugin;

/// Contains code required to handle user-defined states
pub mod state;

/// The core Editor type that stores any state required for the entire editor to function through it's entire run loop
pub struct Editor<S> {
    /// The "user"/macro defined state that the user can access, and all plugins will reference.
    pub state: S,

    /// The user-input state of the editor
    pub input: InputState<Box<dyn Command<S>>>,

    /// The "context", or core state of the editor
    pub cx: Context,
}

/// The "context" of the editor. This is the core state, meaning that
/// it contains everything required for the framework to function.
pub struct Context {
    /// Whether or not the editor should continue running at the end of this frame.
    pub running: bool,

    /// The storage for all buffers in the current editor.
    pub buffers: BufferStorage,

    /// The active (focused) buffer key for the editor
    pub active_key: Option<BufferKey>,
}

impl Context {
    #[must_use]
    fn new() -> Self {
        Self {
            running: true,
            buffers: BufferStorage::default(),
            active_key: None,
        }
    }
}

// State-specific implementations

impl<S: State> Editor<S> {
    /// Given the state type, initialize the editor and prepare it for running
    #[must_use]
    pub fn init() -> Self {
        let mut cx = Context::new();

        let state = S::init(&mut cx);

        Self {
            state,
            input: InputState::default(),
            cx,
        }
    }
}

// Non-state specific implementations

impl<S> Editor<S> {
    /// Handles a passed command through the editor directly.
    pub fn handle(&mut self, command: &dyn Command<S>) -> CommandResult {
        command.handle(&mut self.cx, &mut self.state)
    }
}
