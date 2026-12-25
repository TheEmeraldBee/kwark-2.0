//! `kwark` is a framework for building out your own text-editor in rust.
//!
//! You need to have a light understanding of rust in order to use this crate.
//!
//! This crate implements some default extensions and
//! re-exports everything needed from other kwark crates
//! in order to build your own editor.
//!
//! Everything you will most likely need is re-exported in the root of kwark,
//! then the subcrates you may want are re-exported as well.

pub use kwark_buffer::*;
pub use kwark_core::*;
pub use kwark_ui::*;

/// Runs the given editor with the given backend
///
/// # Errors
///
/// Fails when the underlying backend returns an error from it's `run` function.
/// This should only occur when the backend catches an error that we have no choice but to close the editor because of.
///
pub fn run<B: Backend<S>, S>(backend: B, editor: &mut Editor<S>) -> Result<(), B::Error> {
    backend.run(editor)
}
