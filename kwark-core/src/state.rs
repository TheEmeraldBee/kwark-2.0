use crate::Context;

/// This is the core State trait that tells your editor how to initialize your custom state into the framework.
pub trait State {
    /// Create a new state type for the editor, and register components
    fn init(cx: &mut Context) -> Self;
}
