//! Output, solved once. A command knows nothing about formats: it returns one
//! typed [`Outcome`] or a [`Failure`], and may report [`Momentary`] progress on
//! the way. A [`Printer`] per format decides how those look.
//!
//! **What people see and what programs get can't drift apart.** The human view is
//! drawn from the outcome after a round trip through JSON, so it can only show
//! what JSON and TOON contain. A field added for people reaches both by itself.
//! The one exception must be declared: a type that implements [`Momentary`] is
//! shown while a command runs and left out of the final document.
//!
//! - **Add a command:** return a type and write `impl Outcome for T {}`. Every
//!   format works. Override [`Outcome::view`] for a nicer human view, built from
//!   the shared components in [`View`].
//! - **Add a format:** write a [`Printer`] and list it in [`Format`]. JSON Lines,
//!   for example, would print each momentary value as it arrives. Commands don't
//!   change.

mod human;
mod structured;
mod view;

use std::io::{self, Write};

use clap::ValueEnum;
use hello_rust_core::GreetError;
use serde::{Serialize, de::DeserializeOwned};

pub use view::View;

/// How to print results.
#[derive(Clone, Copy, ValueEnum)]
pub enum Format {
    /// Text for people, with live progress
    Human,
    /// One JSON document, once the command finishes
    Json,
    /// One TOON document, once the command finishes
    Toon,
}

/// A command's result: everything worth knowing once it has finished.
pub trait Outcome: Serialize + DeserializeOwned + PartialEq {
    /// How a person sees it. By default, a plain list of its fields.
    fn view(&self) -> View {
        View::of(self)
    }
}

/// Declares that a type's fields only matter while a command runs. People see
/// them live, and they are left out of JSON and TOON.
pub trait Momentary: Serialize {
    /// How a person sees it. By default, a plain list of its fields.
    fn view(&self) -> View {
        View::of(self)
    }
}

// For commands with no progress to report.
impl Momentary for () {}

/// A command's failure.
#[derive(Serialize)]
pub struct Failure {
    /// A stable identifier for programs to match on.
    code: &'static str,
    /// An explanation for people.
    message: String,
}

impl From<GreetError> for Failure {
    fn from(error: GreetError) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self {
            code: "io",
            message: error.to_string(),
        }
    }
}

/// Shows one command in one format. Standard output is for the result only;
/// anything else goes to standard error.
trait Printer {
    fn progress(&mut self, now: &impl Momentary);
    fn success(&mut self, outcome: &impl Outcome) -> io::Result<()>;
    fn failure(&mut self, failure: &Failure) -> io::Result<()>;
}

/// Runs a command that has no progress to report, prints it in `format`, and
/// returns the exit code.
pub fn report<T: Outcome>(format: Format, command: impl FnOnce() -> Result<T, Failure>) -> u8 {
    report_live(format, |_: &mut dyn FnMut(())| command())
}

/// Like [`report`], for a command that reports progress through the function it
/// is given.
pub fn report_live<T: Outcome, M: Momentary>(
    format: Format,
    command: impl FnOnce(&mut dyn FnMut(M)) -> Result<T, Failure>,
) -> u8 {
    match format {
        Format::Human => print(human::Human::default(), command),
        Format::Json => print(structured::Structured(structured::json), command),
        Format::Toon => print(structured::Structured(structured::toon), command),
    }
}

fn print<T: Outcome, M: Momentary>(
    mut printer: impl Printer,
    command: impl FnOnce(&mut dyn FnMut(M)) -> Result<T, Failure>,
) -> u8 {
    let result = command(&mut |now| printer.progress(&now));
    let (code, written) = match &result {
        Ok(outcome) => (0, printer.success(outcome)),
        Err(failure) => (1, printer.failure(failure)),
    };
    match written {
        Ok(()) => code,
        // The reader went away, as in `hello-rust greet | true`.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => code,
        Err(error) => {
            let _ = writeln!(io::stderr(), "error: could not write output: {error}");
            1
        }
    }
}
