//! Exercise 06: putting loops together.
//!
//! Concepts: early `return`, `while` with a condition, thinking about performance.
//! The last test checks 1_000_000_007 is prime. Trying every divisor up to n is too slow;
//! only check divisors up to the square root (`d * d <= n`).

pub fn is_prime(n: u64) -> bool {
    todo!()
}

/// The n-th prime, 1-based: nth_prime(1) = 2, nth_prime(2) = 3, nth_prime(6) = 13.
/// nth_prime(0) is not meaningful: return 0.
pub fn nth_prime(n: u32) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_numbers() {
        let primes = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];
        for n in 0..30 {
            assert_eq!(is_prime(n), primes.contains(&n), "is_prime({n})");
        }
    }

    #[test]
    fn large_prime_is_fast() {
        assert!(is_prime(1_000_000_007));
        assert!(!is_prime(1_000_000_007 * 3));
    }

    #[test]
    fn square_of_prime_is_not_prime() {
        assert!(!is_prime(49));
        assert!(!is_prime(10_007 * 10_007));
    }

    #[test]
    fn nth() {
        assert_eq!(nth_prime(0), 0);
        assert_eq!(nth_prime(1), 2);
        assert_eq!(nth_prime(6), 13);
        assert_eq!(nth_prime(10_001), 104_743);
    }
}
