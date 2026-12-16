//! Exercise 01: constants, types and arithmetic.
//!
//! Define the three constants below with the right type (`u64`), then use them.
//! Concepts: `const` needs an explicit type, SCREAMING_SNAKE_CASE, integer literals like `1_000`.

pub const SECONDS_PER_MINUTE: u64 = 60;
pub const MINUTES_PER_HOUR: u64 = 60;
pub const HOURS_PER_DAY: u64 = 24;

/// Number of seconds in `days` whole days.
pub fn seconds_in_days(days: u64) -> u64 {
    todo!()
}

/// Converts a duration in seconds into `(hours, minutes, seconds)`.
/// Example: 3_725 -> (1, 2, 5)
/// Hint: integer division `/` and remainder `%`.
pub fn split_duration(total_seconds: u64) -> (u64, u64, u64) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_day() {
        assert_eq!(seconds_in_days(1), 86_400);
    }

    #[test]
    fn zero_days() {
        assert_eq!(seconds_in_days(0), 0);
    }

    #[test]
    fn a_year() {
        assert_eq!(seconds_in_days(365), 31_536_000);
    }

    #[test]
    fn split_examples() {
        assert_eq!(split_duration(0), (0, 0, 0));
        assert_eq!(split_duration(59), (0, 0, 59));
        assert_eq!(split_duration(3_725), (1, 2, 5));
        assert_eq!(split_duration(90_061), (25, 1, 1));
    }
}
