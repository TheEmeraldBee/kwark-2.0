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
pub use kwark_input::*;
pub use kwark_macros::*;
pub use kwark_ui::*;

pub use kwark_text as text;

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

// Re-export kwark for the tests below
extern crate self as kwark;

#[cfg(test)]
mod tests {
    use kwark::*;
    use kwark_core::plugin::Plugin;

    struct PluginA {}

    impl Plugin for PluginA {
        type State = bool;

        fn create_state(&mut self) -> Self::State {
            true
        }

        fn register(&mut self, _cx: &mut Context) {}
    }

    #[derive(Default)]
    struct PluginB;

    impl Plugin for PluginB {
        type State = bool;

        fn create_state(&mut self) -> Self::State {
            false
        }

        fn register(&mut self, _cx: &mut Context) {}
    }

    #[state]
    struct MyState {
        #[plugin(PluginA {})]
        plugin_a: PluginA,

        #[plugin]
        plugin_b: PluginB,

        #[init(3)]
        value: usize,
    }

    #[test]
    fn test_state_macro() {
        let editor = Editor::<MyState>::init();
        assert!(editor.state.plugin_a);
        assert!(!editor.state.plugin_b);
        assert_eq!(editor.state.value, 3);
    }

    #[test]
    #[doc(hidden)]
    /// ```compile_fail
    /// #[derive(State)]
    /// struct UnitStruct {}
    /// ```
    fn test_fail_compile() {}
}
