//! The Node add-on. It only converts types; behaviour belongs in the library.

use napi::{Error, Result, Status};
use napi_derive::napi;

/// One person, greeted.
#[napi(object)]
pub struct Greeting {
    /// Who was greeted
    pub name: String,
    /// What was said to them
    pub message: String,
}

/// Greets `name`, ignoring whitespace around it.
#[napi]
pub fn greet(name: String) -> Result<Greeting> {
    let hello_rust_core::Greeting { name, message } = hello_rust_core::greet(&name)
        .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
    Ok(Greeting { name, message })
}

/// Runs the command line on this process's own standard streams, blocking until
/// it finishes, and returns the exit code.
#[napi]
pub fn run_cli(args: Vec<String>) -> u8 {
    hello_rust_cli::run(args.into_iter().map(Into::into))
}
