//! Exercise 08: integer overflow, the industry way.
//!
//! In debug builds `255u8 + 1` panics. In release builds it silently wraps to 0.
//! Production code says out loud what it wants: `checked_*`, `saturating_*` or `wrapping_*`.
//! Concepts: `Option<T>` (Rust's answer to nullable types: `Some(value)` or `None`),
//! the `?` operator on Option, and the checked/saturating methods on integers.

/// a + b, or None if the result does not fit in a u8.
pub fn checked_add_u8(a: u8, b: u8) -> Option<u8> {
    todo!()
}

/// n! (factorial), or None when it overflows u64. 0! = 1.
/// Hint: inside a loop, `result = result.checked_mul(i)?;` returns None early on overflow.
pub fn checked_factorial(n: u32) -> Option<u64> {
    todo!()
}

/// Volume control: add `delta` (can be negative) to `level`, staying inside 0..=100.
/// Hint: convert to a wider signed type first, then clamp.
pub fn adjust_volume(level: u8, delta: i16) -> u8 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        assert_eq!(checked_add_u8(200, 55), Some(255));
        assert_eq!(checked_add_u8(200, 56), None);
        assert_eq!(checked_add_u8(0, 0), Some(0));
    }

    #[test]
    fn factorial() {
        assert_eq!(checked_factorial(0), Some(1));
        assert_eq!(checked_factorial(1), Some(1));
        assert_eq!(checked_factorial(5), Some(120));
        assert_eq!(checked_factorial(20), Some(2_432_902_008_176_640_000));
        assert_eq!(checked_factorial(21), None);
        assert_eq!(checked_factorial(1_000), None);
    }

    #[test]
    fn volume() {
        assert_eq!(adjust_volume(50, 10), 60);
        assert_eq!(adjust_volume(95, 10), 100);
        assert_eq!(adjust_volume(5, -10), 0);
        assert_eq!(adjust_volume(100, i16::MAX), 100);
        assert_eq!(adjust_volume(0, i16::MIN), 0);
    }
}
