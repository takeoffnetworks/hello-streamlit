//! A dependency-free circuit breaker foundation.

use std::error::Error;
use std::fmt;

/// Configuration errors returned when constructing a [`CircuitBreaker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerError {
    /// The failure threshold must be greater than zero.
    ZeroFailureThreshold,
    /// The reset timeout in milliseconds must be greater than zero.
    ZeroResetTimeout,
}

impl fmt::Display for CircuitBreakerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroFailureThreshold => formatter.write_str("failure threshold must be nonzero"),
            Self::ZeroResetTimeout => formatter.write_str("reset timeout must be nonzero"),
        }
    }
}

impl Error for CircuitBreakerError {}

/// The current state of a [`CircuitBreaker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerState {
    /// Calls may proceed and failures are counted.
    Closed,
    /// The configured failure threshold has been reached.
    Open,
}

/// A circuit breaker configured with a failure threshold and reset timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CircuitBreaker {
    failure_threshold: u64,
    reset_timeout_ms: u64,
    failure_count: u64,
    state: CircuitBreakerState,
}

impl CircuitBreaker {
    /// Creates a circuit breaker with the supplied configuration.
    ///
    /// Both `failure_threshold` and `reset_timeout_ms` must be greater than
    /// zero. The reset timeout is expressed in milliseconds.
    pub const fn new(
        failure_threshold: u64,
        reset_timeout_ms: u64,
    ) -> Result<Self, CircuitBreakerError> {
        if failure_threshold == 0 {
            return Err(CircuitBreakerError::ZeroFailureThreshold);
        }
        if reset_timeout_ms == 0 {
            return Err(CircuitBreakerError::ZeroResetTimeout);
        }

        Ok(Self {
            failure_threshold,
            reset_timeout_ms,
            failure_count: 0,
            state: CircuitBreakerState::Closed,
        })
    }

    /// Returns the number of failures required to open the circuit.
    pub const fn failure_threshold(&self) -> u64 {
        self.failure_threshold
    }

    /// Returns the reset timeout in milliseconds.
    pub const fn reset_timeout_ms(&self) -> u64 {
        self.reset_timeout_ms
    }

    /// Returns the current circuit breaker state.
    pub const fn state(&self) -> CircuitBreakerState {
        self.state
    }

    /// Records a failure and opens the circuit at the configured threshold.
    pub fn record_failure(&mut self) {
        if self.state == CircuitBreakerState::Open {
            return;
        }

        self.failure_count += 1;
        if self.failure_count == self.failure_threshold {
            self.state = CircuitBreakerState::Open;
        }
    }

    /// Records a success, clearing accumulated failures while the circuit is closed.
    pub fn record_success(&mut self) {
        if self.state == CircuitBreakerState::Closed {
            self.failure_count = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CircuitBreaker, CircuitBreakerError, CircuitBreakerState};

    #[test]
    fn accepts_nonzero_configuration() {
        let breaker = CircuitBreaker::new(3, 1_000);

        assert_eq!(
            breaker,
            Ok(CircuitBreaker {
                failure_threshold: 3,
                reset_timeout_ms: 1_000,
                failure_count: 0,
                state: CircuitBreakerState::Closed,
            })
        );
    }

    #[test]
    fn rejects_zero_failure_threshold() {
        assert_eq!(
            CircuitBreaker::new(0, 1_000),
            Err(CircuitBreakerError::ZeroFailureThreshold)
        );
    }

    #[test]
    fn rejects_zero_reset_timeout() {
        assert_eq!(
            CircuitBreaker::new(3, 0),
            Err(CircuitBreakerError::ZeroResetTimeout)
        );
    }

    #[test]
    fn opens_exactly_at_failure_threshold() {
        let mut breaker = CircuitBreaker::new(3, 1_000).unwrap();

        assert_eq!(breaker.state(), CircuitBreakerState::Closed);

        breaker.record_failure();
        assert_eq!(breaker.state(), CircuitBreakerState::Closed);

        breaker.record_failure();
        assert_eq!(breaker.state(), CircuitBreakerState::Closed);

        breaker.record_failure();
        assert_eq!(breaker.state(), CircuitBreakerState::Open);
    }

    #[test]
    fn success_while_closed_resets_consecutive_failures() {
        let mut breaker = CircuitBreaker::new(2, 1_000).unwrap();

        breaker.record_failure();
        breaker.record_success();
        breaker.record_failure();

        assert_eq!(breaker.state(), CircuitBreakerState::Closed);

        breaker.record_failure();
        assert_eq!(breaker.state(), CircuitBreakerState::Open);
    }

    #[test]
    fn success_does_not_close_an_open_breaker() {
        let mut breaker = CircuitBreaker::new(1, 1_000).unwrap();

        breaker.record_failure();
        breaker.record_success();

        assert_eq!(breaker.state(), CircuitBreakerState::Open);
    }
}
