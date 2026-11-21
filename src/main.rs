pub mod aabb;
pub mod assets;
pub mod block_registry;
pub mod chunk_mesh;
pub mod collision;
pub mod collision_shape;
pub mod collision_shape_registry;
pub mod collision_world;
pub mod menu;
pub mod model_json;
pub mod model_resolver;
pub mod parity;
mod platform;
pub mod raycast;
mod renderer;
#[allow(dead_code, unused_imports)]
pub mod vendor;
pub mod voxel_raycast;
pub mod world;
pub mod world_coords;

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
