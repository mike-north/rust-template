//! Text for people: progress as a live line on standard error, if that is a
//! terminal, then the result. It never takes over the screen.

use std::io::{self, IsTerminal, Write};
use std::time::Duration;

use anstream::AutoStream;
use indicatif::ProgressBar;

use super::{Failure, Momentary, Outcome, Printer};

#[derive(Default)]
pub struct Human {
    live: Option<ProgressBar>,
}

impl Human {
    fn clear_progress(&mut self) {
        if let Some(spinner) = self.live.take() {
            spinner.finish_and_clear();
        }
    }
}

impl Printer for Human {
    fn progress(&mut self, now: &impl Momentary) {
        if !io::stderr().is_terminal() {
            return;
        }
        let message = now.view().to_string();
        match &self.live {
            Some(spinner) => spinner.set_message(message),
            None => {
                let spinner = ProgressBar::new_spinner().with_message(message);
                spinner.enable_steady_tick(Duration::from_millis(100));
                self.live = Some(spinner);
            }
        }
    }

    fn success(&mut self, outcome: &impl Outcome) -> io::Result<()> {
        self.clear_progress();
        let text = as_serialized(outcome)?.view().to_string();
        // Drops colours when standard output isn't a terminal or NO_COLOR is set.
        let mut out = AutoStream::auto(io::stdout().lock());
        writeln!(out, "{text}")?;
        out.flush()
    }

    fn failure(&mut self, failure: &Failure) -> io::Result<()> {
        self.clear_progress();
        writeln!(io::stderr(), "error: {}", failure.message)
    }
}

/// Rebuilds an outcome from its JSON, which leaves behind anything that programs
/// wouldn't get. Debug builds, which the tests use, also fail if that happens.
fn as_serialized<T: Outcome>(outcome: &T) -> io::Result<T> {
    let rebuilt = serde_json::from_value(serde_json::to_value(outcome)?)?;
    debug_assert!(
        *outcome == rebuilt,
        "{} hides data from JSON. Serialize every field, or move it to a `Momentary` type",
        std::any::type_name::<T>()
    );
    Ok(rebuilt)
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::*;

    #[derive(Serialize, Deserialize, PartialEq)]
    struct Hiding {
        shown: u8,
        #[serde(skip)]
        hidden: u8,
    }

    impl Outcome for Hiding {}

    #[test]
    #[should_panic(expected = "hides data from JSON")]
    fn a_hidden_field_fails() {
        let _ = as_serialized(&Hiding {
            shown: 1,
            hidden: 2,
        });
    }
}
