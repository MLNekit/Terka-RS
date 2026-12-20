//! Deterministic token-bucket rate limiting.
//!
//! The bucket is time-source free: callers advance it with elapsed seconds.
//! A server loop can therefore drive it from its tick clock, and tests do not
//! depend on wall-clock timing.

use thiserror::Error;

/// Invalid token-bucket configuration.
#[derive(Debug, Error)]
pub enum RateLimitError {
    /// Refill rate and burst must be finite and positive.
    #[error("refill rate and burst must be finite and positive")]
    InvalidConfig,
}

/// Token bucket for packets or connection attempts.
#[derive(Debug, Clone)]
pub struct TokenBucket {
    tokens: f64,
    capacity: f64,
    refill_per_second: f64,
}

impl TokenBucket {
    /// Creates a full bucket.
    pub fn new(refill_per_second: f64, burst: f64) -> Result<Self, RateLimitError> {
        if !refill_per_second.is_finite()
            || refill_per_second <= 0.0
            || !burst.is_finite()
            || burst <= 0.0
        {
            return Err(RateLimitError::InvalidConfig);
        }
        Ok(Self {
            tokens: burst,
            capacity: burst,
            refill_per_second,
        })
    }

    /// Adds tokens for `seconds` elapsed, capped at the burst size.
    pub fn advance(&mut self, seconds: f32) {
        let seconds = f64::from(seconds.max(0.0));
        self.tokens = (self.tokens + self.refill_per_second * seconds).min(self.capacity);
    }

    /// Consumes `cost` tokens if available.
    pub fn try_acquire(&mut self, cost: f64) -> bool {
        if cost <= 0.0 {
            return true;
        }
        if self.tokens >= cost {
            self.tokens -= cost;
            true
        } else {
            false
        }
    }

    /// Tokens currently available.
    #[must_use]
    pub fn tokens(&self) -> f64 {
        self.tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_is_allowed_then_exhausted() {
        let mut bucket = TokenBucket::new(1.0, 3.0).unwrap();
        assert!(bucket.try_acquire(1.0));
        assert!(bucket.try_acquire(1.0));
        assert!(bucket.try_acquire(1.0));
        assert!(!bucket.try_acquire(1.0));
    }

    #[test]
    fn tokens_refill_over_time() {
        let mut bucket = TokenBucket::new(2.0, 2.0).unwrap();
        bucket.try_acquire(2.0);
        assert!(!bucket.try_acquire(1.0));
        bucket.advance(0.5);
        assert!(bucket.try_acquire(1.0));
    }

    #[test]
    fn refill_never_exceeds_the_burst() {
        let mut bucket = TokenBucket::new(100.0, 2.0).unwrap();
        bucket.advance(10.0);
        assert_eq!(bucket.tokens(), 2.0);
    }

    #[test]
    fn a_cost_over_burst_never_succeeds() {
        let mut bucket = TokenBucket::new(1.0, 2.0).unwrap();
        assert!(!bucket.try_acquire(3.0));
    }

    #[test]
    fn invalid_configuration_is_rejected() {
        assert!(TokenBucket::new(0.0, 1.0).is_err());
        assert!(TokenBucket::new(1.0, 0.0).is_err());
        assert!(TokenBucket::new(f64::NAN, 1.0).is_err());
    }
}
