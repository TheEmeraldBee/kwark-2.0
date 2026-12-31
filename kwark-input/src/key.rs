//! This module defines key codes and modifiers

use std::{fmt::Display, num::ParseIntError, str::FromStr};

/// The parse error that can happen when turning a str into a Key or Modifier
#[derive(thiserror::Error, Debug, PartialEq)]
pub enum InputParseError {
    /// The input text was unknown
    #[error("Unknown input text")]
    UnknownInput,

    /// The parsed number for the fn-path didn't parse a valid number
    #[error("Parsing the fn key failed to parse the following number: {0}")]
    FnParseError(ParseIntError),

    /// The modifier parsed is unknown
    #[error("Unknown modifier")]
    UnknownModifier,
}

/// A inputtable key code that can be understood by input bindings
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(missing_docs)]
pub enum Key {
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    BackTab,
    Delete,
    Insert,
    Esc,
    F(u8),
    /// This represents any character that can be represented by a character
    Char(char),
}

impl Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Key::Backspace => "backspace".to_string(),
                Key::Enter => "enter".to_string(),
                Key::Left => "left".to_string(),
                Key::Right => "right".to_string(),
                Key::Up => "up".to_string(),
                Key::Down => "down".to_string(),
                Key::Home => "home".to_string(),
                Key::End => "end".to_string(),
                Key::PageUp => "pageup".to_string(),
                Key::PageDown => "pagedown".to_string(),
                Key::Tab => "tab".to_string(),
                Key::BackTab => "backtab".to_string(),
                Key::Delete => "delete".to_string(),
                Key::Insert => "insert".to_string(),
                Key::Esc => "esc".to_string(),
                Key::F(i) => format!("f{i}"),
                Key::Char(c) => c.to_string(),
            }
        )
    }
}

impl FromStr for Key {
    type Err = InputParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim().to_lowercase();

        Ok(match s.as_str() {
            "backspace" => Self::Backspace,
            "enter" | "return" => Self::Enter,
            "left" => Self::Left,
            "right" => Self::Right,
            "up" => Self::Up,
            "down" => Self::Down,
            "home" => Self::Home,
            "end" => Self::End,
            "pageup" => Self::PageUp,
            "pagedown" => Self::PageDown,
            "tab" => Self::Tab,
            "backtab" => Self::BackTab,
            "delete" => Self::Delete,
            "insert" => Self::Insert,
            "esc" => Self::Esc,
            x if x.starts_with('f') => Self::F(
                s[1..]
                    .parse::<u8>()
                    .map_err(InputParseError::FnParseError)?,
            ),
            x if x.len() == 1 => Self::Char(s.chars().next().expect("Length checked to be one")),
            _ => return Err(InputParseError::UnknownInput),
        })
    }
}

/// Modifiers from a keyboard input source.
///
/// Multiple of these can be true depending on the inputted items.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
#[allow(missing_docs)]
#[allow(clippy::struct_excessive_bools)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub super_: bool,
}

impl Display for Modifiers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut found = false;

        if self.ctrl {
            f.write_str("ctrl")?;
            found = true;
        }

        if self.shift {
            if found {
                f.write_str("-")?;
            }
            f.write_str("shift")?;
            found = true;
        }

        if self.alt {
            if found {
                f.write_str("-")?;
            }
            f.write_str("alt")?;
            found = true;
        }

        if self.super_ {
            if found {
                f.write_str("-")?;
            }
            f.write_str("super")?;
        }

        Ok(())
    }
}

impl Modifiers {
    /// Returns if any of the modifiers are active
    #[must_use]
    pub fn any(&self) -> bool {
        self.ctrl || self.shift || self.alt || self.super_
    }

    /// Sets the value of `ctrl` on the modifiers
    pub fn set_ctrl(&mut self, active: bool) {
        self.ctrl = active;
    }

    /// Sets the value of `shift` on the modifiers
    pub fn set_shift(&mut self, active: bool) {
        self.shift = active;
    }

    /// Sets the value of `alt` on the modifiers
    pub fn set_alt(&mut self, active: bool) {
        self.alt = active;
    }

    /// Sets the value of `super` on the modifiers
    pub fn set_super(&mut self, active: bool) {
        self.super_ = active;
    }
}

impl FromStr for Modifiers {
    type Err = InputParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        if s.is_empty() {
            return Ok(Modifiers::default());
        }

        let mut mods = Modifiers::default();

        for item in s.split('-') {
            let item = item.trim().to_lowercase();

            if item.is_empty() {
                continue;
            }

            match item.as_str() {
                "ctrl" => mods.set_ctrl(true),
                "shift" => mods.set_shift(true),
                "alt" => mods.set_alt(true),
                "super" => mods.set_super(true),
                _ => return Err(InputParseError::UnknownModifier),
            }
        }

        Ok(mods)
    }
}

/// A single keycode input, with a key and it's modifiers
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub struct Input {
    pub key: Key,
    pub mods: Modifiers,
}

impl Input {
    /// Create a new input with no modifiers and the given key
    #[must_use]
    pub fn new(key: Key) -> Self {
        Self {
            key,
            mods: Modifiers::default(),
        }
    }

    /// Set the input to have ctrl pressed
    #[must_use]
    pub fn ctrl(mut self) -> Self {
        self.mods.set_ctrl(true);
        self
    }

    /// Set the input to have shift pressed
    #[must_use]
    pub fn shift(mut self) -> Self {
        self.mods.set_shift(true);
        self
    }

    /// Set the input to have alt pressed
    #[must_use]
    pub fn alt(mut self) -> Self {
        self.mods.set_alt(true);
        self
    }

    /// Set the input to have super pressed
    #[must_use]
    pub fn super_(mut self) -> Self {
        self.mods.set_super(true);
        self
    }
}

impl Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.mods.any() {
            write!(f, "{}-{}", self.mods, self.key)
        } else {
            write!(f, "{}", self.key)
        }
    }
}

impl FromStr for Input {
    type Err = InputParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (mods, key) = if let Some(s) = s.strip_suffix("--") {
            (s, "-")
        } else if s == "-" {
            ("", s)
        } else {
            s.rsplit_once('-').unwrap_or(("", s))
        };

        Ok(Self {
            key: key.parse()?,
            mods: mods.parse()?,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse_key() {
        assert_eq!("backspace".parse::<Key>(), Ok(Key::Backspace));
        assert_eq!("BacKSpACE".parse::<Key>(), Ok(Key::Backspace));
        assert_eq!("f1".parse::<Key>(), Ok(Key::F(1)));
        assert_eq!("F1".parse::<Key>(), Ok(Key::F(1)));
        assert_eq!("c".parse::<Key>(), Ok(Key::Char('c')));
        assert_eq!("C".parse::<Key>(), Ok(Key::Char('c')));
        assert_eq!("ctrl".parse::<Key>(), Err(InputParseError::UnknownInput));
        assert!(matches!(
            "fac".parse::<Key>(),
            Err(InputParseError::FnParseError(_))
        ));
    }

    #[test]
    fn test_parse_mods() {
        assert_eq!(
            "ctrl".parse::<Modifiers>(),
            Ok(Modifiers {
                ctrl: true,
                ..Default::default()
            })
        );
        assert_eq!(
            "CtRl".parse::<Modifiers>(),
            Ok(Modifiers {
                ctrl: true,
                ..Default::default()
            })
        );
        assert_eq!(
            "ctrl-".parse::<Modifiers>(),
            Ok(Modifiers {
                ctrl: true,
                ..Default::default()
            })
        );
        assert_eq!(
            "ctrl-shift".parse::<Modifiers>(),
            Ok(Modifiers {
                ctrl: true,
                shift: true,
                ..Default::default()
            })
        );
    }

    #[test]
    fn test_parse_input() {
        assert_eq!(
            "ctrl-shift-a".parse::<Input>(),
            Ok(Input {
                key: Key::Char('a'),
                mods: Modifiers {
                    ctrl: true,
                    shift: true,
                    ..Default::default()
                }
            })
        );
        assert_eq!(
            "a".parse::<Input>(),
            Ok(Input {
                key: Key::Char('a'),
                mods: Modifiers {
                    ..Default::default()
                }
            })
        );
        assert_eq!(
            "-".parse::<Input>(),
            Ok(Input {
                key: Key::Char('-'),
                mods: Modifiers {
                    ..Default::default()
                }
            })
        );
        assert_eq!(
            "ctrl-shift--".parse::<Input>(),
            Ok(Input {
                key: Key::Char('-'),
                mods: Modifiers {
                    ctrl: true,
                    shift: true,
                    ..Default::default()
                }
            })
        );
        assert_eq!(
            "ctrl-shift".parse::<Input>(),
            Err(InputParseError::UnknownInput)
        );
    }
}
