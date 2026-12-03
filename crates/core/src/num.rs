//! Float helpers with exactly defined behaviour.
//!
//! Rust's `f64::min`/`f64::max` ignore NaN, JavaScript's `Math.min`/`Math.max` propagate it.
//! Summation order changes rounding. These helpers pin both down so results stay bit-identical
//! across platforms and to the JavaScript prototype. Rules: see `docs/determinismus.md`.

/// JavaScript `Math.min(a, b)`: NaN if either is NaN, `-0` is smaller than `+0`.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b {
        a
    } else if b < a {
        b
    } else if a.is_sign_negative() {
        a
    } else {
        b
    }
}

/// JavaScript `Math.max(a, b)`: NaN if either is NaN, `+0` is larger than `-0`.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b {
        a
    } else if b > a {
        b
    } else if a.is_sign_positive() {
        a
    } else {
        b
    }
}

/// JavaScript `Math.min(...values)`; `+Infinity` for an empty slice.
pub fn js_min_all(values: &[f64]) -> f64 {
    values.iter().fold(f64::INFINITY, |acc, &v| js_min(acc, v))
}

/// Left-to-right sum starting with the first element, like JavaScript
/// `values.reduce((a, b) => a + b)`. Returns 0 for an empty slice.
pub fn sum(values: &[f64]) -> f64 {
    match values.split_first() {
        None => 0.0,
        Some((first, rest)) => rest.iter().fold(*first, |acc, &v| acc + v),
    }
}

/// JavaScript truthiness of a number: false for 0, -0 and NaN.
pub fn truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_max_follow_javascript() {
        assert!(js_min(1.0, f64::NAN).is_nan());
        assert!(js_max(f64::NAN, 1.0).is_nan());
        assert!(js_min(0.0, -0.0).is_sign_negative());
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert_eq!(js_min_all(&[3.0, 1.0, 2.0]), 1.0);
        assert_eq!(js_min_all(&[]), f64::INFINITY);
    }

    #[test]
    fn sum_is_left_fold() {
        assert_eq!(sum(&[]), 0.0);
        assert_eq!(sum(&[0.1, 0.2, 0.3]), (0.1 + 0.2) + 0.3);
        assert!(sum(&[-0.0]).is_sign_negative());
    }
}
