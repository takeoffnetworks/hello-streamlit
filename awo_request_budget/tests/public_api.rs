use awo_request_budget::{RequestBudget, RequestBudgetError};

#[test]
fn public_constructor_validates_limits() {
    assert_eq!(RequestBudget::new(0), Err(RequestBudgetError::ZeroLimit));

    let budget = RequestBudget::new(10).unwrap();
    assert_eq!(budget.limit(), 10);
    assert_eq!(budget.remaining(), 10);
}

#[test]
fn public_consume_api_is_deterministic() {
    let mut budget = RequestBudget::new(3).unwrap();

    assert_eq!(budget.consume(1), Ok(()));
    assert_eq!(budget.remaining(), 2);
    assert_eq!(
        budget.consume(3),
        Err(RequestBudgetError::InsufficientCapacity {
            requested: 3,
            remaining: 2,
        })
    );
    assert_eq!(budget.remaining(), 2);
}

#[test]
fn public_api_handles_maximum_limit() {
    let mut budget = RequestBudget::new(u64::MAX).unwrap();

    assert_eq!(budget.consume(u64::MAX - 1), Ok(()));
    assert_eq!(budget.remaining(), 1);
    assert_eq!(budget.consume(1), Ok(()));
    assert_eq!(budget.remaining(), 0);
}
