//! Exercise 02: floating point and functions.
//!
//! Concepts: `f64`, functions whose last expression is the return value (no `return`, no `;`).
//! Formula: F = C * 9/5 + 32. Careful: `9 / 5` on integers is 1. Use `9.0 / 5.0`.

pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    todo!()
}

pub fn fahrenheit_to_celsius(f: f64) -> f64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Never compare floats with ==. Compare with a tolerance.
    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn freezing_and_boiling() {
        assert!(close(celsius_to_fahrenheit(0.0), 32.0));
        assert!(close(celsius_to_fahrenheit(100.0), 212.0));
    }

    #[test]
    fn minus_forty_is_the_same() {
        assert!(close(celsius_to_fahrenheit(-40.0), -40.0));
        assert!(close(fahrenheit_to_celsius(-40.0), -40.0));
    }

    #[test]
    fn round_trip() {
        for c in [-273.15, -10.5, 0.0, 36.6, 1_000.0] {
            assert!(close(fahrenheit_to_celsius(celsius_to_fahrenheit(c)), c));
        }
    }
}
