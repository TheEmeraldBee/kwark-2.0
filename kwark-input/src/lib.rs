//! This crate contains systems for handling a tree-style modal input engine.

pub mod key;
use std::collections::HashMap;

pub use key::*;

mod tree;
pub use tree::*;

/// A single mode that is usable by the `InputState`, text stored is only `a..z` or `0..9` in ascii
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Mode(&'static str);

impl Default for Mode {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl Mode {
    /// The default mode for the editor
    pub const NORMAL: Self = Mode("normal");

    /// Creates a new mode, validating the name
    /// mode names **must** be within the `a..z` or `0..9` char set
    ///
    /// # Panics
    ///
    /// Panics when the text for the mode is invalid
    #[must_use]
    pub const fn new(input: &'static str) -> Self {
        let bytes = input.as_bytes();
        let mut i = 0;

        // Verify the mode name
        while i < bytes.len() {
            assert!(
                !bytes[i].is_ascii_lowercase() && !bytes[i].is_ascii_digit(),
                "Mode names must be `a-z` or `0..9` with no capital letters"
            );

            i += 1;
        }

        Self(input)
    }

    /// Returns the name of the mode in a readable string
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.0
    }
}

/// The result of pressing a new key in the system
#[derive(Copy, Clone, Debug)]
#[must_use]
pub enum PressResult<'a, E> {
    /// The press fully resolved to an event
    Done(&'a E),

    /// The press was taken, and is sitting on another node
    Step,

    /// The press caused the input to "fail", no valid input for that was found.
    Fail,
}

/// The current state of the input, including modes, global keybindings, and the current input list.
#[derive(Debug)]
pub struct InputState<E> {
    mode: Mode,

    mode_trees: HashMap<Mode, InputTree<E>>,
    global_tree: InputTree<E>,

    cur_input: Vec<Input>,
}

impl<E> Default for InputState<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> InputState<E> {
    /// Creates a new input state with a default Normal mode input tree and no binds.
    ///
    /// The default mode is `Mode::NORMAL`
    #[must_use]
    pub fn new() -> Self {
        Self {
            mode: Mode::NORMAL,
            mode_trees: HashMap::from([(Mode::NORMAL, InputTree::default())]),
            global_tree: InputTree::default(),
            cur_input: vec![],
        }
    }

    /// Returns the global mode tree for the state.
    pub fn global(&mut self) -> &mut InputTree<E> {
        &mut self.global_tree
    }

    /// Returns the tree for the given mode.
    ///
    /// If no tree exists yet, it is created.
    pub fn mode(&mut self, mode: Mode) -> &mut InputTree<E> {
        self.mode_trees.entry(mode).or_default()
    }

    /// Returns the mode that the input state is currently in
    pub fn get_mode(&self) -> Mode {
        self.mode
    }

    /// Sets the mode that the input state is interacting in
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode_trees.entry(mode).or_default();
        self.mode = mode;
    }

    /// Returns the current, active input list
    pub fn cur_input(&self) -> &[Input] {
        &self.cur_input
    }

    /// Take and check a single key input, returning the resulting event
    pub fn press(&mut self, key: Input) -> PressResult<'_, E> {
        self.cur_input.push(key);

        let mode_tree = &self.mode_trees[&self.mode];

        let res = match mode_tree.follow(&self.cur_input) {
            FollowResult::Event(event, _) => PressResult::Done(event),
            FollowResult::Node { .. } => PressResult::Step,
            FollowResult::Fail => PressResult::Fail,
        };

        if !matches!(res, PressResult::Fail) {
            return res;
        }

        match self.global_tree.follow(&self.cur_input) {
            FollowResult::Event(event, _) => {
                self.cur_input.clear();
                PressResult::Done(event)
            }
            FollowResult::Node { .. } => PressResult::Step,
            FollowResult::Fail => {
                self.cur_input.clear();
                PressResult::Fail
            }
        }
    }
}
