//! This crate defines a `TextBuffer` type implementing `kwark-buffer`'s abstraction
//!
//! This allows for using a Buffer as a file easily
//!
//! Implements a basic history system as well to allow for undo and redo

use crate::document::{Document, Edit};

pub mod document;

/// A list of changes that could be applied to revert another change
#[derive(Default, Debug, Clone)]
pub struct ChangeSet {
    edits: Vec<Edit>,
}

impl ChangeSet {
    /// Creates a new change set
    pub fn new() -> Self {
        Self { edits: vec![] }
    }
}

#[derive(Default, Debug)]
/// A buffer containing a rope-structure editable text along side cursors.
pub struct TextBuffer {
    // The underlying editable document for the buffer
    doc: Document,

    version: u64,

    current_change: ChangeSet,
}

impl TextBuffer {
    /// Starts a new change set, committing the last changes.
    pub fn commit(&mut self) {
        self.current_change = ChangeSet::new();
    }

    /// Insert the given text at the given `char_idx`.
    pub fn insert(&mut self, char_idx: usize, text: impl Into<String>) {
        self.edit(Edit::Insert {
            char_idx,
            text: text.into(),
        });
    }

    /// Deletes the given character count starting at `char_idx`.
    pub fn delete(&mut self, char_idx: usize, count: usize) {
        self.edit(Edit::Delete { char_idx, count });
    }

    /// Applies the given edit to the document,
    /// then updates the TextBuffer with that data.
    fn edit(&mut self, edit: Edit) {
        let inverse = self.doc.edit(edit);

        if let Some(inverse) = inverse {
            self.version += 1;
            self.current_change.edits.push(inverse);
        }
    }
}
