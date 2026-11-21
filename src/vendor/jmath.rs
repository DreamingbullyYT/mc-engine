//! Stand-in for Horizon's `jmath` (fdlibm-exact Java math, not vendored). Only `random.rs`'s
//! Marsaglia gaussian uses it; every other RandomSource path is exact. Not bit-exact with Java's
//! `Math.log` on all inputs: replace with the fdlibm port before relying on gaussian parity.
pub fn log(x: f64) -> f64 {
    x.ln()
}
