//! Contains the plugin to register and support text-buffers

use kwark_core::plugin::Plugin;

/// Registers everything for utilizing text-buffers in the editor
#[derive(Default)]
pub struct TextBufferPlugin;

impl Plugin for TextBufferPlugin {
    type State = ();
    fn create_state(&mut self) -> Self::State {}

    fn register(&mut self, _cx: &mut kwark_core::Context) {}
}
