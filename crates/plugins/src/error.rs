use std::fmt;

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub error: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub target: String,
    pub cause: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hint: String,
}

impl Failure {
    pub fn new(error: &str, target: impl Into<String>, cause: impl Into<String>, hint: impl Into<String>) -> Failure {
        Failure { error: error.to_string(), target: target.into(), cause: cause.into(), hint: hint.into() }
    }

    pub fn teaches(&self) -> bool {
        !self.hint.is_empty() && self.hint != self.cause
    }

    pub fn choices<S: AsRef<str>>(error: &str, target: impl Into<String>, cause: impl Into<String>, fix: impl Into<String>, names: &[S]) -> Failure {
        let fix = fix.into();
        let shown: Vec<&str> = names.iter().map(AsRef::as_ref).take(8).collect();
        let hint = match shown.is_empty() {
            true => fix,
            false => format!("{fix}; choices: {}", shown.join(", ")),
        };
        Failure::new(error, target, cause, hint)
    }

    pub fn example(error: &str, target: impl Into<String>, cause: impl Into<String>, fix: impl Into<String>, example: impl Into<String>) -> Failure {
        let fix = fix.into();
        let example = example.into();
        let hint = match fix.is_empty() {
            true => format!("Example: {example}"),
            false => format!("{fix} Example: {example}"),
        };
        Failure::new(error, target, cause, hint)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.error)?;
        if !self.target.is_empty() {
            write!(f, " ({})", self.target)?;
        }
        write!(f, ": {}", self.cause)?;
        if !self.hint.is_empty() {
            write!(f, "\nhint: {}", self.hint)?;
        }
        Ok(())
    }
}

impl std::error::Error for Failure {}
