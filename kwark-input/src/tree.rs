//! Defines the `InputTree` type in order to turn user-input into a followable & bindable tree

use crate::{InputParseError, key::Input};

/// A result from trying to follow an input through the tree
///
/// Returns the elements descriptions when possible.
#[derive(Debug, Clone, PartialEq)]
pub enum FollowResult<'a, E> {
    /// Found a leaf event and it's description
    Event(&'a E, Option<&'a str>),

    /// There are more children in the node at this point
    ///
    /// Contains all inputs -> descriptions of the children,
    /// as well as the description of the current node
    Node {
        /// The description of the node that was found
        node_desc: Option<&'a str>,

        /// A list of the inputtable keys, and their descriptions
        /// of the children of this layer.
        children: Vec<(Input, Option<&'a str>)>,
    },

    /// The follow didn't resolve to anything valid
    Fail,
}

#[derive(PartialEq, Debug, Clone)]
enum Node<E> {
    Leaf {
        desc: Option<String>,
        event: E,
    },
    Node {
        desc: Option<String>,
        children: Vec<(Input, Self)>,
    },
}

impl<E> Node<E> {
    fn new_leaf(event: E) -> Self {
        Self::Leaf { desc: None, event }
    }

    fn new_node(children: Vec<(Input, Self)>) -> Self {
        Self::Node {
            desc: None,
            children,
        }
    }

    fn get_desc(&self) -> Option<&str> {
        match self {
            Self::Leaf { desc, .. } | Self::Node { desc, .. } => desc.as_ref().map(String::as_str),
        }
    }

    fn register(&mut self, key: &[Input], event: E) {
        if key.is_empty() {
            if let Self::Leaf { event: e, .. } = self {
                *e = event;
            } else {
                *self = Node::new_leaf(event);
            }

            return;
        }

        match self {
            Self::Leaf { .. } => {
                let mut new_node = Node::new_node(vec![]);

                new_node.register(&key[1..], event);
                *self = Node::new_node(vec![(key[0], new_node)]);
            }

            Self::Node { children, .. } => {
                for (input, child) in children.iter_mut() {
                    if *input == key[0] {
                        child.register(&key[1..], event);
                        return;
                    }
                }

                let mut new_node = Node::new_node(vec![]);

                new_node.register(&key[1..], event);
                children.push((key[0], new_node));
            }
        }
    }

    fn desc(&mut self, key: &[Input], desc: impl Into<String>) {
        if key.is_empty() {
            match self {
                Self::Leaf { desc: d, .. } | Self::Node { desc: d, .. } => *d = Some(desc.into()),
            }

            return;
        }

        match self {
            Self::Leaf { .. } => {
                // Node doesn't exist
            }

            Self::Node { children, .. } => {
                for (input, child) in children.iter_mut() {
                    if *input == key[0] {
                        child.desc(&key[1..], desc);
                        return;
                    }
                }
            }
        }
    }

    fn follow(&self, keys: &[Input]) -> FollowResult<'_, E> {
        if keys.is_empty() {
            return match self {
                Self::Leaf { event, desc } => {
                    FollowResult::Event(event, desc.as_ref().map(String::as_str))
                }
                Self::Node { desc, children } => FollowResult::Node {
                    node_desc: desc.as_ref().map(String::as_str),
                    children: children
                        .iter()
                        .map(|(input, x)| (*input, x.get_desc()))
                        .collect::<Vec<_>>(),
                },
            };
        }
        match self {
            Self::Leaf { .. } => FollowResult::Fail,
            Self::Node { children, .. } => {
                for (input, child) in children {
                    if *input == keys[0] {
                        return child.follow(&keys[1..]);
                    }
                }

                FollowResult::Fail
            }
        }
    }
}

/// A single input tree, that can be registered to, update, and deleted from.
#[derive(Debug)]
pub struct InputTree<E> {
    root: Node<E>,
}

impl<E> Default for InputTree<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> InputTree<E> {
    fn new() -> Self {
        Self {
            root: Node::new_node(vec![]),
        }
    }

    /// Registers a new input node for the given event
    pub fn register(&mut self, keys: &[Input], event: E) -> &mut Self {
        self.root.register(keys, event);
        self
    }

    /// Sets the description for the given key-set, does nothing if the keybind doesn't exist
    pub fn desc(&mut self, keys: &[Input], desc: impl Into<String>) -> &mut Self {
        self.root.desc(keys, desc);
        self
    }

    /// Bind an event with a description to the key-set of input elements
    ///
    /// # Errors
    ///
    /// Returns a `InputParseError` when any one of the keys fails to parse.
    pub fn bind(
        &mut self,
        keys: &[&str],
        event: E,
        desc: Option<impl Into<String>>,
    ) -> Result<&mut Self, InputParseError> {
        let keys = keys
            .iter()
            .map(|x| x.parse::<Input>())
            .collect::<Result<Vec<_>, _>>()?;

        self.register(&keys, event);

        if let Some(desc) = desc {
            self.desc(&keys, desc);
        }

        Ok(self)
    }

    /// Follows an input, and returns whether theres an event or not
    pub fn follow(&self, keys: &[Input]) -> FollowResult<'_, E> {
        self.root.follow(keys)
    }
}

#[cfg(test)]
mod tests {
    use crate::{FollowResult, Input, InputTree, Key::*, tree::Node};

    #[test]
    fn test_tree() {
        let mut tree = InputTree::<()>::new();

        tree.register(&[Input::new(Char('a')), Input::new(Char('a'))], ());
        tree.register(&[Input::new(Char('a')), Input::new(Char('b'))], ());
        tree.register(&[Input::new(Char('a')), Input::new(Char('c'))], ());
        tree.register(&[Input::new(Char('b'))], ());

        assert_eq!(
            tree.root,
            Node::Node {
                desc: None,
                children: vec![
                    (
                        Input::new(Char('a')),
                        Node::Node {
                            desc: None,
                            children: vec![
                                (
                                    Input::new(Char('a')),
                                    Node::Leaf {
                                        desc: None,
                                        event: ()
                                    }
                                ),
                                (
                                    Input::new(Char('b')),
                                    Node::Leaf {
                                        desc: None,
                                        event: ()
                                    }
                                ),
                                (
                                    Input::new(Char('c')),
                                    Node::Leaf {
                                        desc: None,
                                        event: ()
                                    }
                                )
                            ]
                        }
                    ),
                    (
                        Input::new(Char('b')),
                        Node::Leaf {
                            desc: None,
                            event: ()
                        }
                    )
                ]
            }
        );

        assert_eq!(
            tree.follow(&[Input::new(Char('a')), Input::new(Char('b'))]),
            FollowResult::Event(&(), None)
        );
        assert_eq!(
            tree.follow(&[Input::new(Char('a')), Input::new(Char('a'))]),
            FollowResult::Event(&(), None)
        );
        assert_eq!(
            tree.follow(&[Input::new(Char('a'))]),
            FollowResult::Node {
                node_desc: None,
                children: vec![
                    (Input::new(Char('a')), None),
                    (Input::new(Char('b')), None),
                    (Input::new(Char('c')), None),
                ]
            }
        );
    }
}
