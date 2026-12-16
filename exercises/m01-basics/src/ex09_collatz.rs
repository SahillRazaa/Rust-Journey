//! Exercise 09: Option as a return type.
//!
//! Collatz: if n is even, n = n / 2; if odd, n = 3n + 1. Count steps until n == 1.
//! Return None for 0 (the sequence never reaches 1) and None if 3n + 1 would overflow.

pub fn collatz_steps(n: u64) -> Option<u32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values() {
        assert_eq!(collatz_steps(1), Some(0));
        assert_eq!(collatz_steps(2), Some(1));
        assert_eq!(collatz_steps(6), Some(8));
        assert_eq!(collatz_steps(27), Some(111));
        assert_eq!(collatz_steps(1_000_000), Some(152));
    }

    #[test]
    fn zero_is_none() {
        assert_eq!(collatz_steps(0), None);
    }

    #[test]
    fn overflow_is_none() {
        assert_eq!(collatz_steps(u64::MAX), None);
    }
}
