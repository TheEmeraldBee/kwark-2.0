//! This example contains information on how to build a basic custom backend
//! for kwark. This example builds our a basic stdout backend for a simple editor.
#![allow(clippy::wildcard_imports)]

use std::io::{self, Write};

use kwark::{state::State, *};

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

            // In every case, print a message
            println!("Recieved message: {text}");
        }

        Ok(())
    }
}

// Very basic, non-useful state type
struct MyState {}

impl State for MyState {
    fn init() -> Self {
        // Just create the struct
        Self {}
    }

    fn register(&mut self, _cx: &mut Context) {
        // Nothing to register
    }
}

fn main() {
    // Create the editor
    let mut editor = Editor::<MyState>::init();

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
