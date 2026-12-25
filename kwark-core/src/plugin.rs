use crate::Context;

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
