//! Small comparison helpers for reference/parity tests. These functions do
//! not establish vanilla parity by themselves; callers must supply verified
//! reference observations and document their provenance.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    pub absolute: f64,
    pub relative: f64,
}

impl Tolerance {
    pub const EXACT: Self = Self {
        absolute: 0.0,
        relative: 0.0,
    };

    pub const fn new(absolute: f64, relative: f64) -> Self {
        Self {
            absolute,
            relative,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatComparison {
    pub reference: f64,
    pub actual: f64,
    pub absolute_error: f64,
    pub allowed_error: f64,
    pub passed: bool,
}

pub fn compare_f64(reference: f64, actual: f64, tolerance: Tolerance) -> FloatComparison {
    let absolute_error = (actual - reference).abs();
    let allowed_error = tolerance
        .absolute
        .max(tolerance.relative * reference.abs().max(actual.abs()));

    let passed = reference.is_finite()
        && actual.is_finite()
        && tolerance.absolute.is_finite()
        && tolerance.relative.is_finite()
        && tolerance.absolute >= 0.0
        && tolerance.relative >= 0.0
        && absolute_error <= allowed_error;

    FloatComparison {
        reference,
        actual,
        absolute_error,
        allowed_error,
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_comparison_passes_identical_values() {
        let result = compare_f64(12.5, 12.5, Tolerance::EXACT);
        assert!(result.passed);
        assert_eq!(result.absolute_error, 0.0);
        assert_eq!(result.allowed_error, 0.0);
    }

    #[test]
    fn absolute_tolerance_accepts_small_delta_and_rejects_large_delta() {
        let tolerance = Tolerance::new(0.001, 0.0);
        assert!(compare_f64(1.0, 1.0005, tolerance).passed);
        assert!(!compare_f64(1.0, 1.002, tolerance).passed);
    }

    #[test]
    fn relative_tolerance_scales_for_large_values() {
        let tolerance = Tolerance::new(0.0, 0.01);
        assert!(compare_f64(100.0, 100.5, tolerance).passed);
        assert!(!compare_f64(100.0, 102.0, tolerance).passed);
    }

    #[test]
    fn non_finite_values_and_negative_tolerances_fail() {
        assert!(!compare_f64(f64::NAN, 0.0, Tolerance::EXACT).passed);
        assert!(!compare_f64(1.0, f64::INFINITY, Tolerance::EXACT).passed);
        assert!(!compare_f64(1.0, 1.0, Tolerance::new(-1.0, 0.0)).passed);
    }
}
