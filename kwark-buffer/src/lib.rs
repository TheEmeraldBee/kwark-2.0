//! This crate handles generic implementations of buffers.
//!
//! This crate also handles keying into them,
//! storing tab-lists, and their lifecycle.

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    hash::Hash,
};

/// A generic buffer that can be retrieved from a map and rendered/updated
pub trait Buffer: Any {
    /// Return the key that is associated with the given buffer
    fn key(&self) -> BufferKey;

    /// Render the given buffer into a set of nodes to render onto the backend later
    fn render(&self) {
        todo!("Render can't do anything yet")
    }
}

/// A global storage of all buffer types
#[derive(Default)]
pub struct BufferStorage {
    lists: HashMap<BufferKey, Box<dyn Buffer>>,
}

impl BufferStorage {
    /// Inserts the buffer into the list, returning the old one if it exists
    pub fn insert<B: Buffer>(&mut self, buffer: B) -> Option<Box<B>> {
        self.lists
            .insert(buffer.key(), Box::new(buffer))
            .and_then(|x| (x as Box<dyn Any>).downcast().ok())
    }

    /// Inserts a buffer that is pre-boxed (unknown type), returning the old buffer if it exists
    pub fn insert_boxed(&mut self, buffer: Box<dyn Buffer>) -> Option<Box<dyn Buffer>> {
        self.lists.insert(buffer.key(), buffer)
    }

    /// Retrieve an immutable reference to the given buffer key
    ///
    /// Returns `None` if the key or the type is invalid.
    ///
    /// For a mutable version see [`Self::get_mut`]
    pub fn get<B: Buffer>(&self, key: BufferKey) -> Option<&B> {
        self.lists
            .get(&key)
            .and_then(|x| (&**x as &dyn Any).downcast_ref())
    }

    /// Retrieve a mutable reference to the given buffer key
    ///
    /// Returns `None` if the key or the type is invalid.
    ///
    /// For an immutable version see [`Self::get`]
    pub fn get_mut<B: Buffer>(&mut self, key: BufferKey) -> Option<&mut B> {
        self.lists
            .get_mut(&key)
            .and_then(|x| (&mut **x as &mut dyn Any).downcast_mut())
    }
}

/// A key that defines a unique buffer to the editor.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BufferKey {
    list: TypeId,
    /// The hashed value of the key
    key: String,
}

impl BufferKey {
    /// Create a new buffer key based on a buffer type and a unique identifier
    pub fn new<B: Buffer>(key: impl Into<String>) -> Self {
        Self {
            list: TypeId::of::<B>(),
            key: key.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    pub struct MyBuffer {
        pub key: &'static str,
    }

    impl Buffer for MyBuffer {
        fn key(&self) -> BufferKey {
            BufferKey::new::<Self>(self.key)
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct MyBuffer2 {
        pub key: &'static str,
    }

    impl Buffer for MyBuffer2 {
        fn key(&self) -> BufferKey {
            BufferKey::new::<Self>(self.key)
        }
    }

    #[test]
    fn buffer_storage() {
        let mut storage = BufferStorage::default();

        const MY_BUFFER_A: MyBuffer = MyBuffer { key: "Hello" };
        const MY_BUFFER_B: MyBuffer = MyBuffer {
            key: "Hello, World",
        };
        const MY_BUFFER2_A: MyBuffer2 = MyBuffer2 { key: "Hello" };

        // Insertions should all be None (unique)
        assert!(storage.insert(MY_BUFFER_A).is_none());
        assert!(storage.insert(MY_BUFFER_B).is_none());
        assert!(storage.insert(MY_BUFFER2_A).is_none());

        // Prove Unique
        assert_eq!(
            storage
                .get::<MyBuffer>(MY_BUFFER_A.key())
                .expect("Buffer should be inserted"),
            &MY_BUFFER_A
        );
        assert_eq!(
            storage
                .get::<MyBuffer>(MY_BUFFER_B.key())
                .expect("Buffer should be inserted"),
            &MY_BUFFER_B
        );
        assert_eq!(
            storage
                .get::<MyBuffer2>(MY_BUFFER2_A.key())
                .expect("Buffer should be inserted"),
            &MY_BUFFER2_A
        );
    }
}
