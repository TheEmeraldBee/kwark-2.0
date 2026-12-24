//! This crate defines required elements, as well as built in UI-widgets.
//!
//! This crate holds the `Backend` trait that should be implemented on any render-backend you want to support.

use kwark_core::Editor;

/// A single render and event-loop backend that a `kwark` editor can run through.
pub trait Backend<S> {
    /// The error that the backend can return
    type Error;

    /// Given this editor's backend, run the editor through it with the given backend's.
    ///
    /// # Errors
    ///
    /// Errors when the editor, or the UI experiences an error they cannot handle.
    ///
    fn run(self, editor: &mut Editor<S>) -> Result<(), Self::Error>;
}
