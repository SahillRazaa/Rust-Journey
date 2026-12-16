//! Exercise 03: tuples, arrays, destructuring and `for` loops.
//!
//! Concepts: `(a, b)` tuples, `[i32; 5]` fixed-size arrays, `let (x, y) = pair;`,
//! iterating with `for x in arr`.

/// Swap the two values of a pair. Use destructuring, not `.0` / `.1`.
pub fn swap(pair: (i32, i32)) -> (i32, i32) {
    todo!()
}

/// Return `(smallest, largest)` of the array, in one pass, without sorting.
pub fn min_max(values: [i32; 5]) -> (i32, i32) {
    todo!()
}

/// Sum of the elements at even indexes (0, 2, 4).
/// Hint: `for i in 0..values.len()` or `.iter().enumerate()`; try both.
pub fn sum_even_indexes(values: [i32; 5]) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps() {
        assert_eq!(swap((1, 2)), (2, 1));
        assert_eq!(swap((-5, -5)), (-5, -5));
    }

    #[test]
    fn min_max_mixed() {
        assert_eq!(min_max([3, -7, 12, 0, 5]), (-7, 12));
    }

    #[test]
    fn min_max_all_equal() {
        assert_eq!(min_max([4, 4, 4, 4, 4]), (4, 4));
    }

    #[test]
    fn min_max_extremes() {
        assert_eq!(
            min_max([i32::MAX, 0, i32::MIN, 1, -1]),
            (i32::MIN, i32::MAX)
        );
    }

    #[test]
    fn even_indexes() {
        assert_eq!(sum_even_indexes([1, 100, 2, 100, 3]), 6);
        assert_eq!(sum_even_indexes([0, 0, 0, 0, 0]), 0);
    }
}
