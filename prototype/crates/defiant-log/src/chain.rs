//! An error and its causes, as one line.

use std::error::Error;
use std::fmt::Write as _;

/// `error`, then each cause after `: `, as one line.
#[must_use]
pub fn chain(error: &(dyn Error + 'static)) -> String {
    let mut out = error.to_string();
    let mut cause = error.source();
    while let Some(c) = cause {
        // Writing into a String cannot fail.
        // Writing into a String cannot fail.
        write!(out, ": {c}").unwrap_or(());
        cause = c.source();
    }
    out
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fmt;

    use super::chain;

    #[derive(Debug)]
    struct Outer(Inner);
    #[derive(Debug)]
    struct Inner;

    impl fmt::Display for Outer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("outer")
        }
    }
    impl Error for Outer {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }
    impl fmt::Display for Inner {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("inner")
        }
    }
    impl Error for Inner {}

    #[test]
    fn an_error_with_no_cause_is_its_own_message() {
        assert_eq!(chain(&Inner), "inner");
    }

    #[test]
    fn each_cause_follows_after_a_colon() {
        assert_eq!(chain(&Outer(Inner)), "outer: inner");
    }
}
