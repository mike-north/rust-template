//! Reusable components for human views. Commands describe what to show with
//! these, and only this module turns them into text.

use std::fmt;

use anstyle::{Effects, Style};
use serde::Serialize;
use serde_json::Value;

const BOLD: Style = Style::new().effects(Effects::BOLD);

/// Something to show a person.
pub enum View {
    /// Plain text.
    Text(String),
    /// The text that matters most.
    Strong(String),
    /// Labelled values, one per line.
    Fields(Vec<(String, View)>),
    /// Items with a dash before each.
    List(Vec<View>),
    /// Views one below another.
    Stack(Vec<View>),
    /// What is happening, and how many steps are finished.
    Steps {
        /// What is happening now.
        activity: String,
        /// How many steps are finished.
        done: usize,
        /// How many steps there are.
        total: usize,
    },
}

impl View {
    /// The default view: every serialized field, with its name.
    pub fn of(value: &(impl Serialize + ?Sized)) -> Self {
        match serde_json::to_value(value) {
            Ok(value) => Self::of_json(value),
            Err(error) => Self::Text(format!("(can't be shown: {error})")),
        }
    }

    fn of_json(value: Value) -> Self {
        match value {
            Value::Object(fields) => Self::Fields(
                fields
                    .into_iter()
                    .map(|(name, value)| (name.replace('_', " "), Self::of_json(value)))
                    .collect(),
            ),
            Value::Array(items) => Self::List(items.into_iter().map(Self::of_json).collect()),
            Value::String(text) => Self::Text(text),
            Value::Null => Self::Text("none".to_owned()),
            other => Self::Text(other.to_string()),
        }
    }

    fn is_empty(&self) -> bool {
        match self {
            Self::Fields(items) => items.is_empty(),
            Self::List(items) | Self::Stack(items) => items.is_empty(),
            _ => false,
        }
    }

    /// Puts this view after `label`: on the same line if it is a single one,
    /// otherwise indented below it.
    fn labelled(&self, label: &str) -> String {
        if self.is_empty() {
            return format!("{label} none");
        }
        let text = self.to_string();
        match self {
            Self::Fields(_) | Self::List(_) | Self::Stack(_) => {
                format!("{label}\n  {}", text.replace('\n', "\n  "))
            }
            _ => format!("{label} {text}"),
        }
    }
}

impl fmt::Display for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines: Vec<String> = match self {
            Self::Text(text) => return f.write_str(text),
            Self::Strong(text) => return write!(f, "{BOLD}{text}{BOLD:#}"),
            Self::Steps {
                activity,
                done,
                total,
            } => return write!(f, "{activity} ({done}/{total})"),
            Self::Fields(fields) => fields
                .iter()
                .map(|(name, view)| view.labelled(&format!("{name}:")))
                .collect(),
            Self::List(items) => items.iter().map(|item| item.labelled("-")).collect(),
            Self::Stack(items) => items.iter().map(View::to_string).collect(),
        };
        f.write_str(&lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_view_shows_every_field() {
        let value = serde_json::json!({
            "full_name": "Ada", "email": null, "tags": ["a", "b"], "pets": [{"age": 3}], "cars": [],
        });
        assert_eq!(
            View::of(&value).to_string(),
            "full name: Ada\nemail: none\ntags:\n  - a\n  - b\npets:\n  -\n    age: 3\ncars: none"
        );
    }
}
