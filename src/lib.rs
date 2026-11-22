pub mod assets;
pub mod menu;
pub mod platform;
pub mod renderer;
pub mod stitch;

#[cfg(not(target_os = "android"))]
pub use platform::run;
