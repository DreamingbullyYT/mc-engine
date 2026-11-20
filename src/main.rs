pub mod aabb;
pub mod block_registry;
mod platform;
mod renderer;
pub mod world_coords;
pub mod world;

fn main() {
    #[cfg(not(target_os = "android"))]
    if let Err(error) = platform::run() {
        eprintln!("mc-engine startup failed: {error}");
        std::process::exit(1);
    }

    #[cfg(target_os = "android")]
    println!("mc-engine: Android runtime entry integration is pending");
}

#[cfg(test)]
mod tests {
    #[test]
    fn bootstrap_test_runs() {
        assert_eq!(2 + 2, 4);
    }
}
