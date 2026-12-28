//! The standalone binary. Everything happens in [`hello_rust_cli::run`].
#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    hello_rust_cli::run(std::env::args_os().skip(1)).into()
}
