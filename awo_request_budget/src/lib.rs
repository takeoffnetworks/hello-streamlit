//! A deterministic, dependency-free request budget.

use core::fmt;

/// An error returned while creating or consuming a [`RequestBudget`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestBudgetError {
    /// A request budget must have a nonzero limit.
    ZeroLimit,
    /// The requested amount is greater than the remaining capacity.
    InsufficientCapacity { requested: u64, remaining: u64 },
}

impl fmt::Display for RequestBudgetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroLimit => formatter.write_str("request budget limit must be nonzero"),
            Self::InsufficientCapacity {
                requested,
                remaining,
            } => write!(
                formatter,
                "requested {requested} units, but only {remaining} remain"
            ),
        }
    }
}

impl std::error::Error for RequestBudgetError {}

/// Tracks the unconsumed capacity of a fixed request limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestBudget {
    limit: u64,
    remaining: u64,
}

impl RequestBudget {
    /// Creates a budget with `limit` available units.
    ///
    /// Returns [`RequestBudgetError::ZeroLimit`] when `limit` is zero.
    pub fn new(limit: u64) -> Result<Self, RequestBudgetError> {
        if limit == 0 {
            return Err(RequestBudgetError::ZeroLimit);
        }

        Ok(Self {
            limit,
            remaining: limit,
        })
    }

    /// Returns the original limit.
    #[must_use]
    pub const fn limit(&self) -> u64 {
        self.limit
    }

    /// Returns the capacity that has not yet been consumed.
    #[must_use]
    pub const fn remaining(&self) -> u64 {
        self.remaining
    }

    /// Consumes `amount` units without changing the budget on failure.
    pub fn consume(&mut self, amount: u64) -> Result<(), RequestBudgetError> {
        match self.remaining.checked_sub(amount) {
            Some(remaining) => {
                self.remaining = remaining;
                Ok(())
            }
            None => Err(RequestBudgetError::InsufficientCapacity {
                requested: amount,
                remaining: self.remaining,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RequestBudget, RequestBudgetError};

    #[test]
    fn rejects_zero_limit() {
        assert_eq!(RequestBudget::new(0), Err(RequestBudgetError::ZeroLimit));
    }

    #[test]
    fn accepts_nonzero_limit_and_reports_capacity() {
        let budget = RequestBudget::new(12).unwrap();

        assert_eq!(budget.limit(), 12);
        assert_eq!(budget.remaining(), 12);
    }

    #[test]
    fn consumes_capacity_and_can_be_exhausted() {
        let mut budget = RequestBudget::new(5).unwrap();

        assert_eq!(budget.consume(2), Ok(()));
        assert_eq!(budget.remaining(), 3);
        assert_eq!(budget.consume(3), Ok(()));
        assert_eq!(budget.remaining(), 0);
    }

    #[test]
    fn failed_consumption_preserves_capacity() {
        let mut budget = RequestBudget::new(4).unwrap();

        assert_eq!(
            budget.consume(5),
            Err(RequestBudgetError::InsufficientCapacity {
                requested: 5,
                remaining: 4,
            })
        );
        assert_eq!(budget.remaining(), 4);
    }

    #[test]
    fn handles_unsigned_integer_boundary_without_overflow() {
        let mut budget = RequestBudget::new(u64::MAX).unwrap();

        assert_eq!(budget.consume(u64::MAX), Ok(()));
        assert_eq!(budget.remaining(), 0);
        assert_eq!(
            budget.consume(1),
            Err(RequestBudgetError::InsufficientCapacity {
                requested: 1,
                remaining: 0,
            })
        );
    }
}
