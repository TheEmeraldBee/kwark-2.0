//! This example contains information on how to build a basic custom backend
//! for kwark. This example builds our a basic stdout backend for a simple editor.
#![allow(clippy::wildcard_imports)]

use std::io::{self, Write};

use kwark::{
    command::{BufferCommand, CommandResult, OnBuffer},
    commands::Quit,
    text::{TextBuffer, commands::Insert},
    *,
};

/// A basic `stdout` IO printing backend
pub struct PrintBackend;

// Support all state types by using a generic `S` type here.
//
// If we required a plugin, or other trait on State, we could require that here.
impl<S> Backend<S> for PrintBackend {
    type Error = io::Error;
    fn run(self, editor: &mut Editor<S>) -> Result<(), Self::Error> {
        let mut text = String::with_capacity(120);

        // Loop while we're running
        while editor.cx.running {
            text.clear();

            // Print a little prompt for the user, and flush it to the screen
            print!("kwark > ");
            io::stdout().flush()?;

            // We don't want to handle stdin errors, so we'll just crash the editor in that case
            io::stdin().read_line(&mut text)?;

            let text = text.trim();

            // Just check if they want to quit
            if text == "quit" {
                // Note here that the editor doesn't instantly exit. If you want some behaviour to not happen, plan that this variable may be set at some point.
                editor.cx.running = false;
            }

            let key = match text.parse::<Input>() {
                Ok(key) => key,
                Err(e) => {
                    eprintln!("Failed to parse input to keycode due to error: {e}");
                    continue;
                }
            };

            match editor.input.press(key) {
                PressResult::Done(e) => {
                    if let CommandResult::Failure(e) = e.handle(&mut editor.cx, &mut editor.state) {
                        eprintln!("Failed to handle command due to error: {e}");
                    }
                }
                PressResult::Step => println!("Input Recieved, In Chord"),
                PressResult::Fail => println!("Input Recieved, Nothing Done"),
            }

            // In every case, print a message
            println!("Recieved message: {text}");
        }

        Ok(())
    }
}

struct PrintBuffer;

impl<S> BufferCommand<S> for PrintBuffer {
    type Buffer = TextBuffer;
    fn handle(&self, buf: &mut Self::Buffer, _state: &mut S) -> CommandResult {
        println!("{}", buf.slice(0..usize::MAX).collect::<String>());

        CommandResult::Success
    }
}

// Very basic, non-useful state type
#[state]
struct MyState {
    #[plugin]
    text: text::plugin::TextBufferPlugin,
}

fn main() {
    // Create the editor
    let mut editor = Editor::<MyState>::init();

    let buf = TextBuffer::from_path("./Cargo.toml").unwrap();

    editor.cx.active_key = Some(buf.key());

    editor.cx.buffers.insert(buf);

    editor
        .input
        .global()
        .bind(&["q", "q"], Box::new(Quit), None)
        .unwrap();

    editor
        .input
        .global()
        .bind(
            &["i"],
            Box::new(OnBuffer(Insert {
                pos: 0,
                text: "hello, world".into(),
            })),
            None,
        )
        .unwrap();

    editor
        .input
        .global()
        .bind(&["p"], Box::new(OnBuffer(PrintBuffer)), None)
        .unwrap();

    match kwark::run(PrintBackend, &mut editor) {
        Ok(()) => {
            println!("Thank you for using `kwark`");
        }
        Err(e) => {
            eprintln!("Kwark failed to run and exited with error: {e}");

            // Exit with a failure code
            std::process::exit(1);
        }
    }
}
