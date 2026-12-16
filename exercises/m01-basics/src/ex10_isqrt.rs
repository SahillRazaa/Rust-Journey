//! Exercise 10 (challenge): integer square root by binary search.
//!
//! Return the largest r such that r * r <= n. No floats allowed (`f64::sqrt` loses
//! precision above 2^53, which is exactly the kind of bug that ships to production).
//! Watch out: `mid * mid` overflows for large `mid`. Find a way to compare without overflowing.

pub fn isqrt(n: u64) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        let expected = [0, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3];
        for (n, want) in expected.iter().enumerate() {
            assert_eq!(isqrt(n as u64), *want, "isqrt({n})");
        }
    }

    #[test]
    fn perfect_squares() {
        for r in [10u64, 1_000, 65_535, 3_037_000_499] {
            assert_eq!(isqrt(r * r), r);
            assert_eq!(isqrt(r * r - 1), r - 1);
        }
    }

    #[test]
    fn largest_input() {
        assert_eq!(isqrt(u64::MAX), 4_294_967_295);
    }

    #[test]
    fn float_would_be_wrong_here() {
        // (2^32 - 1)^2: too big for f64 to represent exactly, so a float sqrt can be off by one.
        let n = 18_446_744_065_119_617_025u64;
        let r = isqrt(n);
        assert_eq!(r, 4_294_967_295);
        assert!(r <= n / r);
    }
}
