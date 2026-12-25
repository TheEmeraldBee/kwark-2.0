//! This module contains the `Document`,
//! as well as [`Edit`], which is used to apply
//! (and reverse) edits on a document.

use std::{
    io::{self, Read},
    ops::Range,
};

/// The text and history storage for a text-buffer
///
/// Clamps all edits to be no-ops, or clamp ranges into a valid range so that nothing can fail.
#[derive(Debug)]
pub struct Document {
    rope: ropey::Rope,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// Creates a new text-rope for the editor
    #[must_use]
    pub fn new() -> Self {
        Self {
            rope: ropey::Rope::new(),
        }
    }

    /// Reads all text from the passed reader, and builds a new `Document` out of it.
    ///
    /// # Errors
    ///
    /// Fails when ropey fails to build the Rope from the reader.
    pub fn from_reader(reader: impl Read) -> io::Result<Self> {
        Ok(Self {
            rope: ropey::Rope::from_reader(reader)?,
        })
    }

    /// Runs a given edit, and returns the inverse of it.
    ///
    /// Returns `None` if the change didn't apply due to out of bounds errors.
    pub fn edit(&mut self, edit: Edit) -> Option<Edit> {
        match edit {
            Edit::Insert { char_idx, text } => {
                if char_idx > self.rope.len_chars() {
                    return None;
                }

                let char_count = text.chars().count();

                self.rope.insert(char_idx, &text);

                Some(Edit::Delete {
                    char_idx,
                    count: char_count,
                })
            }

            Edit::Delete { char_idx, count } => {
                let clamped_start = (char_idx).min(self.rope.len_chars());
                let clamped_end = (char_idx + count).min(self.rope.len_chars());

                if clamped_end == clamped_start {
                    return None;
                }

                let text = self.rope.slice(clamped_start..clamped_end).to_string();

                self.rope.remove(clamped_start..clamped_end);

                Some(Edit::Insert {
                    char_idx: clamped_start,
                    text,
                })
            }
        }
    }

    /// Returns the underlying text-structure (rope)
    /// in order to access fine operations
    /// on the text buffer
    ///
    /// Once you use this function,
    /// it is on the developer using this to avoid
    /// causing panics from inside of ropey.
    #[must_use]
    pub fn rope(&self) -> &ropey::Rope {
        &self.rope
    }

    /// Slices the underlying text and returns a valid string for it.
    ///
    /// Returns an empty string if out of bounds, and clamps the range when possible
    pub fn slice(&self, range: Range<usize>) -> impl Iterator<Item = &str> {
        let clamped_start = (range.start).min(self.rope.len_chars());
        let clamped_end = (range.end).min(self.rope.len_chars());
        self.rope.slice(clamped_start..clamped_end).chunks()
    }
}

/// A single edit that can be applied to a buffer
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// Inserts text at the given char index
    Insert {
        /// The char index to start at
        char_idx: usize,

        /// The text to insert
        text: String,
    },

    /// Deletes test starting at a char index
    Delete {
        /// The index to start deleting from
        char_idx: usize,

        /// The number of characters to delete
        count: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        let mut doc = Document::new();

        let inverse = doc.edit(Edit::Insert {
            char_idx: 0,
            text: "Hello world".to_string(),
        });

        assert_eq!(doc.rope.to_string(), "Hello world");
        assert_eq!(
            inverse,
            Some(Edit::Delete {
                char_idx: 0,
                count: 11
            })
        );

        // This one is out of range and should fail
        let inverse = doc.edit(Edit::Insert {
            char_idx: 15,
            text: "Hello, World".to_string(),
        });

        assert_eq!(doc.rope.to_string(), "Hello world");
        assert_eq!(inverse, None);

        let inverse = doc.edit(Edit::Insert {
            char_idx: 5,
            text: ",".to_string(),
        });

        assert_eq!(doc.rope.to_string(), "Hello, world");
        assert_eq!(
            inverse,
            Some(Edit::Delete {
                char_idx: 5,
                count: 1
            })
        );
    }

    #[test]
    fn test_delete() {
        let mut doc = Document::new();

        doc.edit(Edit::Insert {
            char_idx: 0,
            text: "This is some bad text".to_string(),
        });

        let inverse = doc.edit(Edit::Delete {
            char_idx: 13,
            count: 4,
        });

        assert_eq!(doc.rope.to_string(), "This is some text");
        assert_eq!(
            inverse,
            Some(Edit::Insert {
                char_idx: 13,
                text: "bad ".into(),
            })
        );

        let inverse = doc.edit(Edit::Delete {
            char_idx: 25,
            count: 20,
        });

        assert_eq!(doc.rope.to_string(), "This is some text");
        assert_eq!(inverse, None);
    }
}
