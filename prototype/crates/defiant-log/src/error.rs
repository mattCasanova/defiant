//! Why the logger could not start.

use std::error::Error;
use std::fmt;

/// Why [`crate::start`] failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogError {
    /// A logger was already set in this process.
    AlreadySet,
}

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadySet => f.write_str("a logger is already set"),
        }
    }
}

impl Error for LogError {}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::LogError;

    #[test]
    fn a_logger_already_set_says_so() {
        assert_eq!(LogError::AlreadySet.to_string(), "a logger is already set");
        assert!(LogError::AlreadySet.source().is_none());
    }
}
