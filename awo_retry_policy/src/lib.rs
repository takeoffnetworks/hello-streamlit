//! Bounded retry policy primitives.

use std::error::Error;
use std::fmt;

/// A retry policy that permits a fixed maximum number of attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    max_attempts: u32,
    base_delay_ms: u64,
    max_delay_ms: u64,
}

/// An error returned when a retry policy configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryPolicyError {
    /// A policy must permit at least one attempt.
    ZeroMaxAttempts,
    /// The base delay must be nonzero.
    ZeroBaseDelay,
    /// The maximum delay must be nonzero.
    ZeroMaxDelay,
    /// The base delay cannot exceed the maximum delay.
    BaseDelayExceedsMaxDelay,
}

impl fmt::Display for RetryPolicyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMaxAttempts => {
                formatter.write_str("maximum attempts must be greater than zero")
            }
            Self::ZeroBaseDelay => formatter.write_str("base delay must be greater than zero"),
            Self::ZeroMaxDelay => formatter.write_str("maximum delay must be greater than zero"),
            Self::BaseDelayExceedsMaxDelay => {
                formatter.write_str("base delay must not exceed maximum delay")
            }
        }
    }
}

impl Error for RetryPolicyError {}

impl RetryPolicy {
    /// Creates a policy with bounded attempts and exponential backoff delays.
    ///
    /// Returns an error when any argument is zero or when `base_delay_ms`
    /// exceeds `max_delay_ms`.
    pub fn new(
        max_attempts: u32,
        base_delay_ms: u64,
        max_delay_ms: u64,
    ) -> Result<Self, RetryPolicyError> {
        if max_attempts == 0 {
            return Err(RetryPolicyError::ZeroMaxAttempts);
        }
        if base_delay_ms == 0 {
            return Err(RetryPolicyError::ZeroBaseDelay);
        }
        if max_delay_ms == 0 {
            return Err(RetryPolicyError::ZeroMaxDelay);
        }
        if base_delay_ms > max_delay_ms {
            return Err(RetryPolicyError::BaseDelayExceedsMaxDelay);
        }

        Ok(Self {
            max_attempts,
            base_delay_ms,
            max_delay_ms,
        })
    }

    /// Returns the maximum number of attempts permitted by this policy.
    pub const fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Returns the delay for the first attempt, in milliseconds.
    pub const fn base_delay_ms(&self) -> u64 {
        self.base_delay_ms
    }

    /// Returns the maximum delay, in milliseconds.
    pub const fn max_delay_ms(&self) -> u64 {
        self.max_delay_ms
    }

    /// Returns whether an attempt at the zero-based `attempt_count` is permitted.
    pub const fn allows_attempt(&self, attempt_count: u32) -> bool {
        attempt_count < self.max_attempts
    }

    /// Returns the capped exponential backoff delay for a zero-based attempt.
    ///
    /// The delay doubles for each attempt. An uncapped result that exceeds
    /// `max_delay_ms`, including because of arithmetic overflow, is capped at
    /// `max_delay_ms`. The calculation is defined even for disallowed attempts.
    pub const fn delay_ms(&self, attempt_index: u32) -> u64 {
        let Some(multiplier) = 2_u64.checked_pow(attempt_index) else {
            return self.max_delay_ms;
        };
        let Some(delay) = self.base_delay_ms.checked_mul(multiplier) else {
            return self.max_delay_ms;
        };

        if delay > self.max_delay_ms {
            self.max_delay_ms
        } else {
            delay
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RetryPolicy, RetryPolicyError};

    #[test]
    fn constructs_with_positive_maximum() {
        let policy = RetryPolicy::new(3, 100, 1_000);

        assert_eq!(policy.map(|value| value.max_attempts()), Ok(3));
    }

    #[test]
    fn rejects_zero_maximum() {
        assert_eq!(
            RetryPolicy::new(0, 100, 1_000),
            Err(RetryPolicyError::ZeroMaxAttempts)
        );
    }

    #[test]
    fn enforces_maximum_attempt_boundary() {
        let policy = RetryPolicy::new(3, 100, 1_000);

        assert_eq!(policy.map(|value| value.allows_attempt(0)), Ok(true));
        assert_eq!(policy.map(|value| value.allows_attempt(2)), Ok(true));
        assert_eq!(policy.map(|value| value.allows_attempt(3)), Ok(false));
        assert_eq!(
            policy.map(|value| value.allows_attempt(u32::MAX)),
            Ok(false)
        );
    }
}
