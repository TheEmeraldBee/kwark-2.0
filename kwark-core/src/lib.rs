//! This is the core library for kwark, handling the earliest points of the editor that users will probably want
//!
//! This contains Plugins, the Editor type, and everything needed to "complete" an editor **without** an actual UI

use kwark_buffer::BufferStorage;

/// A Plugin is a single piece of data that can be inserted into an editor with some state and register code.
pub trait Plugin {
    /// The State that this plugin keeps. If it doesn't need any, use `()`
    type State;

    /// Given the plugin, return the starting state of the Plugin.
    fn create_state(&mut self) -> Self::State;

    /// Registers anything needed in the core of the editor into the editor.
    fn register(&mut self, cx: &mut Context);
}

/// Whether or not a given State contains (has) a given plugin's required state.
///
/// Should be used by plugins that must have state when registering commands or similar.
///
/// Having this allows `kwark` to build out your state using pre-defined types that you can't accidentally mis-name or mis-understand.
pub trait Has<P: Plugin> {
    /// Retrieves the state as an immutable reference
    fn retrieve(&self) -> &P::State;

    /// Retrieves the state as a mutable reference
    fn retrieve_mut(&mut self) -> &mut P::State;
}

/// This is the core State trait that tells your editor how to initialize your custom state into the framework.
pub trait State {
    /// Create a new state type for the editor
    fn init() -> Self;

    /// Register any required components for the state into the editor's Context
    fn register(&mut self, cx: &mut Context);
}

/// The core Editor type that stores any state required for the entire editor to function through it's entire run loop
pub struct Editor<S> {
    /// The "user"/macro defined state that the user can access, and all plugins will reference.
    pub state: S,
    /// The "context", or core state of the editor
    pub cx: Context,
}

/// The "context" of the editor. This is the core state, meaning that
/// it contains everything required for the minimal-version (the real)
/// of the framework to function.
pub struct Context {
    /// Whether or not the editor should continue running at the end of this frame.
    pub running: bool,

    /// The storage for all buffers in the current editor.
    pub buffers: BufferStorage,
}

impl Context {
    #[must_use]
    fn new() -> Self {
        Self {
            running: true,
            buffers: BufferStorage::default(),
        }
    }
}

impl<S: State> Editor<S> {
    /// Given the state type, initialize the editor and prepare it for running
    #[must_use]
    pub fn init() -> Self {
        Self {
            state: S::init(),
            cx: Context::new(),
        }
    }
}

impl<S> Editor<S> {}
