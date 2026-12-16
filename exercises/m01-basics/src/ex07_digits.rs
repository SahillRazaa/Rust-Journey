//! Exercise 07: integer manipulation without converting to strings.
//!
//! Concepts: `% 10` gives the last digit, `/ 10` drops it, type conversion with `as` and `From`.
//! Do NOT use `.to_string()` here; do it with arithmetic.

/// Sum of the decimal digits. digit_sum(9045) = 18
pub fn digit_sum(n: u64) -> u32 {
    todo!()
}

/// Reverse the digits. reverse_digits(1200) = 21
/// The input is at most 10^18, so the result always fits in a u64.
pub fn reverse_digits(n: u64) -> u64 {
    todo!()
}

/// True if the number reads the same both ways. 0 counts as a palindrome.
pub fn is_palindrome(n: u64) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(digit_sum(0), 0);
        assert_eq!(digit_sum(9045), 18);
        assert_eq!(digit_sum(999_999_999_999), 108);
    }

    #[test]
    fn reverses() {
        assert_eq!(reverse_digits(0), 0);
        assert_eq!(reverse_digits(7), 7);
        assert_eq!(reverse_digits(1200), 21);
        assert_eq!(reverse_digits(123_456_789), 987_654_321);
    }

    #[test]
    fn palindromes() {
        assert!(is_palindrome(0));
        assert!(is_palindrome(1_234_321));
        assert!(!is_palindrome(10));
        assert!(!is_palindrome(123));
    }
}
