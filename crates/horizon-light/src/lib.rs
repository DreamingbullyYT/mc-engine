// Ported from horizon crates/horizon-client-render/src/lib.rs at commit 4e25c24d (LGPL-3.0-or-later).
//! Horizon's vanilla light engine as a standalone crate: pure CPU light propagation.
pub use horizon_core::fast_hash;
pub mod blocks;
pub mod chunk;
pub mod light;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

mod spans {
    /// Upstream's telemetry span; here a plain call of the closure.
    pub fn time<R>(_name: &str, f: impl FnOnce() -> R) -> R {
        f()
    }
}
