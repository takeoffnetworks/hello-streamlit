use awo_retry_policy::{RetryPolicy, RetryPolicyError};

#[test]
fn completed_policy_enforces_attempts_and_calculates_backoff() {
    let policy = RetryPolicy::new(3, 100, 350);

    assert_eq!(policy.map(|value| value.max_attempts()), Ok(3));
    assert_eq!(policy.map(|value| value.base_delay_ms()), Ok(100));
    assert_eq!(policy.map(|value| value.max_delay_ms()), Ok(350));
    assert_eq!(policy.map(|value| value.allows_attempt(0)), Ok(true));
    assert_eq!(policy.map(|value| value.allows_attempt(2)), Ok(true));
    assert_eq!(policy.map(|value| value.allows_attempt(3)), Ok(false));
    assert_eq!(policy.map(|value| value.delay_ms(0)), Ok(100));
    assert_eq!(policy.map(|value| value.delay_ms(1)), Ok(200));
    assert_eq!(policy.map(|value| value.delay_ms(2)), Ok(350));
    assert_eq!(policy.map(|value| value.delay_ms(3)), Ok(350));
}

#[test]
fn delay_caps_when_exponential_arithmetic_would_overflow() {
    let policy = RetryPolicy::new(1, u64::MAX - 1, u64::MAX);

    assert_eq!(policy.map(|value| value.delay_ms(0)), Ok(u64::MAX - 1));
    assert_eq!(policy.map(|value| value.delay_ms(1)), Ok(u64::MAX));
    assert_eq!(policy.map(|value| value.delay_ms(u32::MAX)), Ok(u64::MAX));
}

#[test]
fn rejects_invalid_delay_configuration() {
    assert_eq!(
        RetryPolicy::new(1, 0, 10),
        Err(RetryPolicyError::ZeroBaseDelay)
    );
    assert_eq!(
        RetryPolicy::new(1, 1, 0),
        Err(RetryPolicyError::ZeroMaxDelay)
    );
    assert_eq!(
        RetryPolicy::new(1, 11, 10),
        Err(RetryPolicyError::BaseDelayExceedsMaxDelay)
    );
}
