//! Exercise 04: `if` is an expression.
//!
//! Concepts: `let x = if cond { a } else { b };` (like Kotlin's `if` expression),
//! `String` vs string literals, `format!` and `.to_string()`.

/// Classic FizzBuzz for a single number:
/// multiple of 15 -> "FizzBuzz", of 3 -> "Fizz", of 5 -> "Buzz", otherwise the number itself.
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// Letter grade for a score out of 100:
/// 90..=100 -> 'A', 80..=89 -> 'B', 70..=79 -> 'C', 60..=69 -> 'D', below 60 -> 'F'.
/// Scores above 100 are invalid: return '?'.
/// Write it as a single `if / else if` expression, no `return` keyword.
pub fn grade(score: u8) -> char {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fizzbuzz_values() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(98), "98");
        assert_eq!(fizzbuzz(0), "FizzBuzz");
    }

    #[test]
    fn grades() {
        assert_eq!(grade(100), 'A');
        assert_eq!(grade(90), 'A');
        assert_eq!(grade(89), 'B');
        assert_eq!(grade(70), 'C');
        assert_eq!(grade(60), 'D');
        assert_eq!(grade(59), 'F');
        assert_eq!(grade(0), 'F');
        assert_eq!(grade(101), '?');
        assert_eq!(grade(255), '?');
    }
}
