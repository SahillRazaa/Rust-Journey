//! Exercise 05: `loop`, `while`, `for` and ranges.
//!
//! Concepts: `loop` can return a value with `break value;`, ranges `0..n` vs `0..=n`,
//! `let mut` and shadowing.

/// The n-th Fibonacci number, with fib(0) = 0, fib(1) = 1. Iterative, no recursion.
/// fib(93) is the largest that fits in a u64; you do not need to handle n > 93.
pub fn fib(n: u32) -> u64 {
    todo!()
}

/// Smallest power of two that is >= n. For n = 0 return 1.
/// Required: use `loop` and return the answer with `break value`.
pub fn next_power_of_two(n: u64) -> u64 {
    todo!()
}

/// Sum of all numbers below `limit` that are multiples of 3 or 5.
/// sum_of_multiples(10) = 3 + 5 + 6 + 9 = 23
pub fn sum_of_multiples(limit: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fib_small() {
        let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34];
        for (n, want) in expected.iter().enumerate() {
            assert_eq!(fib(n as u32), *want, "fib({n})");
        }
    }

    #[test]
    fn fib_largest_u64() {
        assert_eq!(fib(93), 12_200_160_415_121_876_738);
    }

    #[test]
    fn powers_of_two() {
        assert_eq!(next_power_of_two(0), 1);
        assert_eq!(next_power_of_two(1), 1);
        assert_eq!(next_power_of_two(5), 8);
        assert_eq!(next_power_of_two(64), 64);
        assert_eq!(next_power_of_two(1_000_000), 1_048_576);
    }

    #[test]
    fn multiples() {
        assert_eq!(sum_of_multiples(10), 23);
        assert_eq!(sum_of_multiples(0), 0);
        assert_eq!(sum_of_multiples(1_000), 233_168);
    }
}
