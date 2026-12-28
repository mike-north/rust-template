//! The library. Real behaviour goes here; the command line, the MCP server and
//! the Node add-on are thin layers over it.
//!
//! Results are plain data. Each layer decides how to show them, so a field added
//! here reaches JSON, TOON, MCP and TypeScript callers together.
#![forbid(unsafe_code)]

use std::thread::sleep;
use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One person, greeted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Greeting {
    /// Who was greeted
    pub name: String,
    /// What was said to them
    pub message: String,
}

/// Several people, greeted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Greetings {
    /// The greetings, in the order the names were given
    pub greetings: Vec<Greeting>,
}

/// How long a name is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LetterCount {
    /// The name that was measured
    pub name: String,
    /// How many letters it has, leaving out spaces and punctuation
    pub letters: usize,
}

/// How far [`greet_many`] has got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GreetingProgress {
    /// Who is being greeted now.
    pub name: String,
    /// How many people have been greeted.
    pub done: usize,
    /// How many people there are.
    pub total: usize,
}

/// Why a greeting could not be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GreetError {
    /// The name was empty or only whitespace.
    #[error("name must not be blank")]
    BlankName,
}

impl GreetError {
    /// A stable identifier for programs to match on.
    pub fn code(&self) -> &'static str {
        match self {
            Self::BlankName => "blank_name",
        }
    }
}

/// Greets `name`, ignoring whitespace around it.
///
/// # Errors
///
/// Returns [`GreetError::BlankName`] if nothing is left after trimming.
pub fn greet(name: &str) -> Result<Greeting, GreetError> {
    match name.trim() {
        "" => Err(GreetError::BlankName),
        name => Ok(Greeting {
            name: name.to_owned(),
            message: format!("Hello, {name}!"),
        }),
    }
}

/// Counts the letters in `name`, in any alphabet.
pub fn count_letters(name: &str) -> LetterCount {
    LetterCount {
        name: name.to_owned(),
        letters: name.chars().filter(|c| c.is_alphabetic()).count(),
    }
}

/// Greets each of `names`, taking `pause` over each one. It stands in for any
/// slow operation: it reports progress as it goes, then returns one result.
///
/// # Errors
///
/// Stops at the first name that [`greet`] rejects.
pub fn greet_many(
    names: &[String],
    pause: Duration,
    mut on_progress: impl FnMut(GreetingProgress),
) -> Result<Greetings, GreetError> {
    let mut greetings = Vec::with_capacity(names.len());
    for name in names {
        on_progress(GreetingProgress {
            name: name.trim().to_owned(),
            done: greetings.len(),
            total: names.len(),
        });
        sleep(pause);
        greetings.push(greet(name)?);
    }
    Ok(Greetings { greetings })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_trimmed_name() {
        let greeting = greet("  Ada ").unwrap();
        assert_eq!(greeting.name, "Ada");
        assert_eq!(greeting.message, "Hello, Ada!");
    }

    #[test]
    fn rejects_a_blank_name() {
        assert_eq!(greet(" \t"), Err(GreetError::BlankName));
    }

    #[test]
    fn counts_letters_only() {
        assert_eq!(count_letters("Zoë O'Hara").letters, 8);
    }

    #[test]
    fn reports_progress_before_each_step() {
        let names = ["Ada".to_owned(), "Grace".to_owned()];
        let mut steps = Vec::new();
        let result = greet_many(&names, Duration::ZERO, |p| {
            steps.push((p.name, p.done, p.total));
        })
        .unwrap();
        assert_eq!(
            steps,
            [("Ada".to_owned(), 0, 2), ("Grace".to_owned(), 1, 2)]
        );
        assert_eq!(result.greetings[1].message, "Hello, Grace!");
    }
}
