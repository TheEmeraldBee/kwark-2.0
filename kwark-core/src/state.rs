use crate::Context;

/// This is the core State trait that tells your editor how to initialize your custom state into the framework.
pub trait State {
    /// Create a new state type for the editor
    fn init() -> Self;

    /// Register any required components for the state into the editor's Context
    fn register(&mut self, cx: &mut Context);
}
