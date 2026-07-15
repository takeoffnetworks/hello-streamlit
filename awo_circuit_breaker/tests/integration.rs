use awo_circuit_breaker::{CircuitBreaker, CircuitBreakerError, CircuitBreakerState};

#[test]
fn construction_accepts_valid_configuration() -> Result<(), CircuitBreakerError> {
    let breaker = CircuitBreaker::new(3, 1_000)?;

    assert_eq!(breaker.failure_threshold(), 3);
    assert_eq!(breaker.reset_timeout_ms(), 1_000);
    assert_eq!(breaker.state(), CircuitBreakerState::Closed);
    assert!(!breaker.is_recovery_eligible(u64::MAX));

    Ok(())
}

#[test]
fn construction_rejects_zero_configuration_values() {
    assert_eq!(
        CircuitBreaker::new(0, 1_000),
        Err(CircuitBreakerError::ZeroFailureThreshold)
    );
    assert_eq!(
        CircuitBreaker::new(3, 0),
        Err(CircuitBreakerError::ZeroResetTimeout)
    );
}

#[test]
fn failures_open_the_circuit_at_the_threshold() -> Result<(), CircuitBreakerError> {
    let mut breaker = CircuitBreaker::new(2, 1_000)?;

    breaker.record_failure(10);
    assert_eq!(breaker.state(), CircuitBreakerState::Closed);

    breaker.record_failure(20);
    assert_eq!(breaker.state(), CircuitBreakerState::Open);

    Ok(())
}

#[test]
fn recovery_becomes_eligible_at_the_reset_timeout() -> Result<(), CircuitBreakerError> {
    let mut breaker = CircuitBreaker::new(1, 1_000)?;
    breaker.record_failure(5_000);

    assert!(!breaker.is_recovery_eligible(5_999));
    assert!(breaker.is_recovery_eligible(6_000));
    assert!(breaker.is_recovery_eligible(6_001));

    Ok(())
}

#[test]
fn extreme_timestamps_do_not_overflow() -> Result<(), CircuitBreakerError> {
    let mut full_range_breaker = CircuitBreaker::new(1, u64::MAX)?;
    full_range_breaker.record_failure(0);

    assert!(!full_range_breaker.is_recovery_eligible(u64::MAX - 1));
    assert!(full_range_breaker.is_recovery_eligible(u64::MAX));

    let mut rollback_breaker = CircuitBreaker::new(1, 1)?;
    rollback_breaker.record_failure(u64::MAX);

    assert!(!rollback_breaker.is_recovery_eligible(0));
    assert!(!rollback_breaker.is_recovery_eligible(u64::MAX));

    Ok(())
}
