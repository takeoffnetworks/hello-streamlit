//! Bounded retry policy primitives.

use std::error::Error;
use std::fmt;

/// A retry policy that permits a fixed maximum number of attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    max_attempts: u32,
}

/// An error returned when a retry policy configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryPolicyError {
    /// A policy must permit at least one attempt.
    ZeroMaxAttempts,
}

impl fmt::Display for RetryPolicyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMaxAttempts => {
                formatter.write_str("maximum attempts must be greater than zero")
            }
        }
    }
}

impl Error for RetryPolicyError {}

impl RetryPolicy {
    /// Creates a policy that permits at most `max_attempts` attempts.
    ///
    /// Returns an error when `max_attempts` is zero.
    pub fn new(max_attempts: u32) -> Result<Self, RetryPolicyError> {
        if max_attempts == 0 {
            return Err(RetryPolicyError::ZeroMaxAttempts);
        }

        Ok(Self { max_attempts })
    }

    /// Returns the maximum number of attempts permitted by this policy.
    pub const fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Returns whether an attempt at the zero-based `attempt_count` is permitted.
    pub const fn allows_attempt(&self, attempt_count: u32) -> bool {
        attempt_count < self.max_attempts
    }
}

#[cfg(test)]
mod tests {
    use super::{RetryPolicy, RetryPolicyError};

    #[test]
    fn constructs_with_positive_maximum() {
        let policy = RetryPolicy::new(3);

        assert_eq!(policy.map(|value| value.max_attempts()), Ok(3));
    }

    #[test]
    fn rejects_zero_maximum() {
        assert_eq!(RetryPolicy::new(0), Err(RetryPolicyError::ZeroMaxAttempts));
    }

    #[test]
    fn enforces_maximum_attempt_boundary() {
        let policy = RetryPolicy::new(3);

        assert_eq!(policy.map(|value| value.allows_attempt(0)), Ok(true));
        assert_eq!(policy.map(|value| value.allows_attempt(2)), Ok(true));
        assert_eq!(policy.map(|value| value.allows_attempt(3)), Ok(false));
        assert_eq!(
            policy.map(|value| value.allows_attempt(u32::MAX)),
            Ok(false)
        );
    }
}
