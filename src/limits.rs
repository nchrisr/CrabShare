use std::time::{Duration, Instant};

/// A per-connection token bucket for incoming client text and binary messages.
/// Owned by one connection task, so it needs no lock.
pub struct MessageBudget {
    /// Time earned per message: one second divided by the refill rate.
    cost: Duration,
    /// The most credit the bucket holds: `capacity` messages' worth.
    max_credit: Duration,
    /// Tokens kept as time, not as a float: `Duration` is whole nanoseconds,
    /// so small refills add up exactly (ten 0.1s in f64 sum to 0.999...).
    credit: Duration,
    last_refill: Instant,
    dropped: u64,
}

impl MessageBudget {
    /// A full bucket: `capacity` messages may arrive at once, and it refills
    /// at `refill_per_second`, never past `capacity`. `now` is the start time.
    pub fn new(capacity: u32, refill_per_second: u32, now: Instant) -> MessageBudget {
        let cost = Duration::from_secs(1)
            .checked_div(refill_per_second)
            .expect("refill rate should be above zero because it is a fixed constant");
        let max_credit = cost.saturating_mul(capacity);
        MessageBudget {
            cost: cost,
            max_credit: max_credit,
            credit: max_credit,
            last_refill: now,
            dropped: 0,
        }
    }

    /// Refills for the time since the last call, then takes one token.
    /// False if the bucket is empty. Takes `now` so tests need no sleeping.
    pub fn try_take(&mut self, now: Instant) -> bool {
        // Saturating: a `now` earlier than the last call counts as no time passed.
        let elapsed = now.saturating_duration_since(self.last_refill);
        self.credit = self.credit.saturating_add(elapsed).min(self.max_credit);
        self.last_refill = now;

        if self.credit < self.cost {
            return false;
        }
        self.credit -= self.cost;
        true
    }

    /// Counts a dropped message. Returns the count when it reaches a power of
    /// two (1, 2, 4, 8, ...), so a flood logs a few lines, not one per message.
    pub fn record_drop(&mut self) -> Option<u64> {
        self.dropped = self.dropped.saturating_add(1);
        if self.dropped.is_power_of_two() {
            Some(self.dropped)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_all(budget: &mut MessageBudget, now: Instant) -> u32 {
        let mut taken = 0;
        while budget.try_take(now) {
            taken += 1;
            assert!(taken <= 10_000, "the bucket should run out");
        }
        taken
    }

    #[test]
    fn starts_full_and_allows_a_burst_of_capacity() {
        let start = Instant::now();
        let mut budget = MessageBudget::new(100, 20, start);

        assert_eq!(take_all(&mut budget, start), 100);
        assert!(!budget.try_take(start));
    }

    #[test]
    fn refills_with_time() {
        let start = Instant::now();
        let mut budget = MessageBudget::new(100, 20, start);
        take_all(&mut budget, start);

        // 20 per second is one every 50 ms.
        assert!(!budget.try_take(start + Duration::from_millis(40)));
        assert!(budget.try_take(start + Duration::from_millis(50)));
        assert_eq!(take_all(&mut budget, start + Duration::from_secs(1)), 19);
    }

    #[test]
    fn small_steps_add_up() {
        // Ten calls 5 ms apart are 50 ms in all: exactly one token.
        // A bucket that rounds each step down to whole tokens never refills.
        let start = Instant::now();
        let mut budget = MessageBudget::new(100, 20, start);
        take_all(&mut budget, start);

        let mut refilled = 0;
        for step in 1..=10 {
            if budget.try_take(start + Duration::from_millis(5 * step)) {
                refilled += 1;
            }
        }
        assert_eq!(refilled, 1);
    }

    #[test]
    fn never_holds_more_than_capacity() {
        let start = Instant::now();
        let mut budget = MessageBudget::new(100, 20, start);
        take_all(&mut budget, start);

        let much_later = start + Duration::from_secs(3600);
        assert_eq!(take_all(&mut budget, much_later), 100);
    }

    #[test]
    fn record_drop_reports_powers_of_two() {
        let mut budget = MessageBudget::new(1, 1, Instant::now());
        let mut reported = Vec::new();
        for _ in 0..20 {
            if let Some(count) = budget.record_drop() {
                reported.push(count);
            }
        }
        assert_eq!(reported, vec![1, 2, 4, 8, 16]);
    }
}
