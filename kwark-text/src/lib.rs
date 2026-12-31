//! This crate defines a `TextBuffer` type implementing `kwark-buffer`'s abstraction
//!
//! This allows for using a Buffer as a file easily
//!
//! Implements a basic history system as well to allow for undo and redo

use std::{io, ops::Range, path::PathBuf};

use crate::document::{Document, Edit};

pub mod document;

pub mod commands;
pub mod plugin;

/// A list of changes that could be applied to revert another change
#[derive(Default, Debug, Clone)]
pub struct ChangeSet {
    edits: Vec<Edit>,
}

impl ChangeSet {
    /// Creates a new change set
    #[must_use]
    pub const fn new() -> Self {
        Self { edits: vec![] }
    }
}

#[derive(Default, Debug)]
/// A buffer containing a rope-structure editable text along side cursors.
pub struct TextBuffer {
    // The underlying editable document for the buffer
    doc: Document,

    path: String,

    version: u64,

    undo_stack: Vec<ChangeSet>,
    redo_stack: Vec<ChangeSet>,

    current_change: ChangeSet,
}

impl TextBuffer {
    /// Opens the file for the path, and builds a new text buffer for it.
    ///
    /// # Errors
    ///
    /// Fails when opening the file fails, or reading the text into the rope fails.
    pub fn from_path(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();

        let path_text = path.display().to_string();

        let reader = std::fs::File::open(path)?;

        Ok(Self {
            doc: Document::from_reader(reader)?,
            path: path_text,

            ..Default::default()
        })
    }

    /// Retrieves the current path for the buffer
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Set's the buffer's path to the given value
    pub fn set_path(&mut self, path: impl Into<String>) {
        self.path = path.into();
    }

    /// Starts a new change set, committing the last changes.
    pub fn commit(&mut self) {
        if self.current_change.edits.is_empty() {
            return;
        }

        let change = std::mem::take(&mut self.current_change);

        self.undo_stack.push(change);
    }

    /// Pops from the undo stack, and applies the operations
    pub fn undo(&mut self) -> bool {
        let Some(change) = self.undo_stack.pop() else {
            return false;
        };

        self.commit();

        for edit in change.edits.into_iter().rev() {
            self.edit(edit, false);
        }

        // The current change is our redo
        let redo_change = std::mem::take(&mut self.current_change);

        self.redo_stack.push(redo_change);

        true
    }

    /// Pops from the redo stack, and applies the operations
    pub fn redo(&mut self) -> bool {
        let Some(change) = self.redo_stack.pop() else {
            return false;
        };

        self.commit();

        for edit in change.edits.into_iter().rev() {
            self.edit(edit, false);
        }

        // The current change is our undo
        let undo_change = std::mem::take(&mut self.current_change);

        self.undo_stack.push(undo_change);

        true
    }

    /// Insert the given text at the given `char_idx`.
    ///
    /// Returns `true` if an edit was actually applied.
    pub fn insert(&mut self, char_idx: usize, text: impl Into<String>) -> bool {
        self.edit(
            Edit::Insert {
                char_idx,
                text: text.into(),
            },
            true,
        )
    }

    /// Deletes the given character count starting at `char_idx`.
    ///
    /// Returns `true` if an edit was actually applied
    pub fn delete(&mut self, char_idx: usize, count: usize) -> bool {
        self.edit(Edit::Delete { char_idx, count }, true)
    }

    /// Applies the given edit to the document,
    /// then updates the buffer with that data.
    ///
    /// Returns `true` if an edit was actually applied
    fn edit(&mut self, edit: Edit, clear_stack: bool) -> bool {
        let inverse = self.doc.edit(edit);

        if clear_stack {
            self.redo_stack.clear();
        }

        if let Some(inverse) = inverse {
            self.version += 1;
            self.current_change.edits.push(inverse);
            return true;
        }

        false
    }

    /// Slices the underlying text, and returns the valid chunks in that range
    ///
    /// Clamps the slice into the range,
    /// and returns an empty string if the range
    /// is entirely out of bounds.
    pub fn slice(&self, range: Range<usize>) -> impl Iterator<Item = &str> {
        self.doc.slice(range)
    }
}

impl kwark_buffer::Buffer for TextBuffer {
    fn key(&self) -> kwark_buffer::BufferKey {
        kwark_buffer::BufferKey::new::<Self>(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ops() {
        let mut buf = TextBuffer::default();
        assert!(buf.insert(0, "Hello, World"));
        assert_eq!(buf.slice(0..30).collect::<String>(), "Hello, World");

        assert!(buf.delete(5, 1));
        assert_eq!(buf.slice(0..30).collect::<String>(), "Hello World");

        buf.commit();
        assert!(buf.undo());

        // No Text Left
        assert_eq!(buf.slice(0..30).collect::<String>(), "");

        // Redo brought back the text
        assert!(buf.redo());
        assert_eq!(buf.slice(0..30).collect::<String>(), "Hello World");
    }
}
