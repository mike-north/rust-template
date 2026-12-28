//! The command line, as a function. The standalone binary and the Node add-on
//! both call [`run`], so they can't drift apart.
//!
//! `run` uses the process's own standard streams, environment and signal
//! handling. The add-on is loaded into the Node process, so those are the same
//! ones a standalone binary would get: streaming, terminal detection and
//! Control-C need no forwarding through JavaScript.
#![forbid(unsafe_code)]

mod mcp;
mod output;

use std::ffi::OsString;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use clap::{Parser, Subcommand};
use hello_rust_core::{Greeting, GreetingProgress, Greetings, LetterCount};

use output::{Format, Momentary, Outcome, View, report, report_live};

/// Says hello, from Rust.
#[derive(Parser)]
#[command(name = "hello-rust", version)]
struct Cli {
    /// How to print the result
    #[arg(long, global = true, value_enum, default_value = "human")]
    format: Format,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Greet someone
    Greet {
        /// Who to greet
        #[arg(default_value = "world")]
        name: String,
    },
    /// Greet several people slowly, showing progress
    GreetMany {
        /// Who to greet. With no names, reads one per line from standard input
        names: Vec<String>,
        /// How long to take over each person, in milliseconds
        #[arg(long, default_value_t = 400)]
        pause_ms: u64,
    },
    /// Count the letters in a name
    CountLetters {
        /// The name to measure
        name: String,
    },
    /// Serve `greet` to an AI assistant, as an MCP server over stdio
    Mcp,
}

/// Runs the command line and returns its exit code. `args` excludes the program
/// name.
pub fn run(args: impl IntoIterator<Item = OsString>) -> u8 {
    let code = catch_unwind(AssertUnwindSafe(|| dispatch(args))).unwrap_or(101);
    // A binary flushes stdout as it exits, but a library inside Node doesn't.
    let _ = io::stdout().flush();
    code
}

fn dispatch(args: impl IntoIterator<Item = OsString>) -> u8 {
    let args = std::iter::once(OsString::from("hello-rust")).chain(args);
    let Cli { format, command } = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            // Covers --help and --version too, which exit with 0.
            let _ = error.print();
            return u8::try_from(error.exit_code()).unwrap_or(1);
        }
    };
    match command {
        Command::Greet { name } => report(format, || Ok(hello_rust_core::greet(&name)?)),
        Command::GreetMany { names, pause_ms } => report_live(format, |on_progress| {
            let names = if names.is_empty() {
                io::stdin().lines().collect::<io::Result<_>>()?
            } else {
                names
            };
            let pause = Duration::from_millis(pause_ms);
            Ok(hello_rust_core::greet_many(&names, pause, on_progress)?)
        }),
        Command::CountLetters { name } => {
            report(format, || Ok(hello_rust_core::count_letters(&name)))
        }
        Command::Mcp => match mcp::serve() {
            Ok(()) => 0,
            Err(error) => {
                let _ = writeln!(io::stderr(), "error: {error}");
                1
            }
        },
    }
}

impl Outcome for Greeting {
    fn view(&self) -> View {
        View::Strong(self.message.clone())
    }
}

impl Outcome for Greetings {
    fn view(&self) -> View {
        View::Stack(self.greetings.iter().map(Outcome::view).collect())
    }
}

impl Momentary for GreetingProgress {
    fn view(&self) -> View {
        View::Steps {
            activity: format!("Greeting {}", self.name),
            done: self.done,
            total: self.total,
        }
    }
}

// The default view is enough here, so there is nothing to write.
impl Outcome for LetterCount {}
