//! Formats for programs: no progress, then exactly one document on standard
//! output, which is the result or `{ error: { code, message } }`.

use std::io::{self, Write};

use serde::Serialize;
use serde_json::Value;

use super::{Failure, Momentary, Outcome, Printer};

/// Prints with the given encoder.
pub struct Structured(pub fn(&Value) -> io::Result<String>);

pub fn json(value: &Value) -> io::Result<String> {
    Ok(value.to_string())
}

pub fn toon(value: &Value) -> io::Result<String> {
    toon_format::encode_default(value).map_err(io::Error::other)
}

impl Structured {
    fn write(&self, document: &impl Serialize) -> io::Result<()> {
        let mut text = (self.0)(&serde_json::to_value(document)?)?;
        text.push('\n');
        let mut out = io::stdout().lock();
        out.write_all(text.as_bytes())?;
        out.flush()
    }
}

impl Printer for Structured {
    fn progress(&mut self, _: &impl Momentary) {}

    fn success(&mut self, outcome: &impl Outcome) -> io::Result<()> {
        self.write(outcome)
    }

    fn failure(&mut self, failure: &Failure) -> io::Result<()> {
        #[derive(Serialize)]
        struct Document<'a> {
            error: &'a Failure,
        }
        self.write(&Document { error: failure })
    }
}
