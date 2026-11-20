//! World-backed broadphase collection for generic block collision shapes.
//! Block-state semantics remain the caller's responsibility; this module never
//! guesses vanilla mappings and never treats unloaded chunks as empty space.

use crate::aabb::Aabb;
use crate::collision_shape::CollisionShape;
use crate::world::{BlockLookup, BlockPos, BlockStateId, World};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObstacleQueryError {
    QueryOutsideWorldBounds,
    UnloadedBlock(BlockPos),
    MissingCollisionShape {
        position: BlockPos,
        state: BlockStateId,
    },
}

/// Collect world-space collision boxes intersecting the query.
/// The resolver must return a shape for every encountered state, including
/// explicitly empty shapes. Missing mappings and unloaded chunks are errors.
pub fn collect_obstacles<'a, F>(
    world: &World,
    query: Aabb,
    mut shape_for_state: F,
) -> Result<Vec<Aabb>, ObstacleQueryError>
where
    F: FnMut(BlockStateId) -> Option<&'a CollisionShape>,
{
    if (0..3).any(|axis| query.min[axis] == query.max[axis]) {
        return Ok(Vec::new());
    }
    let min = block_range_coordinate(query.min, false)?;
    let max = block_range_coordinate(query.max, true)?;
    let mut obstacles = Vec::new();

    for y in min[1]..=max[1] {
        for z in min[2]..=max[2] {
            for x in min[0]..=max[0] {
                let position = BlockPos::new(x, y, z);
                let state = match world.get_block(position) {
                    BlockLookup::Known(state) => state,
                    BlockLookup::Unloaded => {
                        return Err(ObstacleQueryError::UnloadedBlock(position));
                    }
                };
                let shape = shape_for_state(state)
                    .ok_or(ObstacleQueryError::MissingCollisionShape { position, state })?;
                let offset = [x as f64, y as f64, z as f64];
                for local_box in shape.boxes() {
                    let world_box = local_box.translated(offset);
                    if world_box.intersects(query) {
                        obstacles.push(world_box);
                    }
                }
            }
        }
    }

    Ok(obstacles)
}

fn block_range_coordinate(
    point: [f64; 3],
    exclusive_upper_bound: bool,
) -> Result<[i32; 3], ObstacleQueryError> {
    let mut result = [0; 3];
    for axis in 0..3 {
        let coordinate = if exclusive_upper_bound {
            point[axis].ceil() - 1.0
        } else {
            point[axis].floor()
        };
        if !coordinate.is_finite() || coordinate < i32::MIN as f64 || coordinate > i32::MAX as f64 {
            return Err(ObstacleQueryError::QueryOutsideWorldBounds);
        }
        result[axis] = coordinate as i32;
    }
    Ok(result)
}

/// Collect using the engine's explicit state-to-shape registry.
pub fn collect_registered_obstacles(
    world: &World,
    query: Aabb,
    registry: &crate::collision_shape_registry::CollisionShapeRegistry,
) -> Result<Vec<Aabb>, ObstacleQueryError> {
    collect_obstacles(world, query, |state| registry.get(state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{ChunkPos, WorldEvent};

    const AIR: BlockStateId = BlockStateId(0);
    const SOLID: BlockStateId = BlockStateId(1);

    fn loaded_world(position: ChunkPos, default_state: BlockStateId) -> World {
        let mut world = World::new();
        world.apply(WorldEvent::ChunkLoaded {
            position,
            default_state,
        });
        world
    }

    #[test]
    fn gathers_only_shapes_intersecting_query_across_negative_coordinates() {
        let world = loaded_world(ChunkPos::new(-1, -1), SOLID);
        let empty = CollisionShape::empty();
        let full = CollisionShape::full_cube();
        let query = Aabb::new([-1.8, 2.1, -1.8], [-0.2, 2.9, -0.2]);
        let obstacles = collect_obstacles(&world, query, |state| match state {
            AIR => Some(&empty),
            SOLID => Some(&full),
            _ => None,
        })
        .unwrap();

        assert_eq!(obstacles.len(), 4);
        assert!(obstacles.iter().all(|obstacle| obstacle.intersects(query)));
    }

    #[test]
    fn registered_shapes_are_used_by_world_query() {
        let world = loaded_world(ChunkPos::new(0, 0), SOLID);
        let mut registry = crate::collision_shape_registry::CollisionShapeRegistry::new();
        registry
            .register(SOLID, CollisionShape::full_cube())
            .unwrap();
        let query = Aabb::new([0.1; 3], [0.9; 3]);
        assert_eq!(
            collect_registered_obstacles(&world, query, &registry)
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn registered_empty_shape_is_not_a_missing_mapping() {
        let world = loaded_world(ChunkPos::new(0, 0), AIR);
        let mut registry = crate::collision_shape_registry::CollisionShapeRegistry::new();
        registry.register(AIR, CollisionShape::empty()).unwrap();
        let query = Aabb::new([0.1; 3], [0.9; 3]);
        assert!(
            collect_registered_obstacles(&world, query, &registry)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn unloaded_chunks_are_not_treated_as_empty() {
        let world = World::new();
        let empty = CollisionShape::empty();
        let query = Aabb::new([0.1; 3], [0.9; 3]);
        assert_eq!(
            collect_obstacles(&world, query, |_| Some(&empty)),
            Err(ObstacleQueryError::UnloadedBlock(BlockPos::new(0, 0, 0)))
        );
    }

    #[test]
    fn missing_state_mapping_is_reported() {
        let world = loaded_world(ChunkPos::new(0, 0), SOLID);
        let query = Aabb::new([0.1; 3], [0.9; 3]);
        assert_eq!(
            collect_obstacles(&world, query, |_| None),
            Err(ObstacleQueryError::MissingCollisionShape {
                position: BlockPos::new(0, 0, 0),
                state: SOLID,
            })
        );
    }

    #[test]
    fn empty_shape_is_valid_and_produces_no_obstacles() {
        let world = loaded_world(ChunkPos::new(0, 0), AIR);
        let empty = CollisionShape::empty();
        let query = Aabb::new([0.1; 3], [0.9; 3]);
        assert!(
            collect_obstacles(&world, query, |_| Some(&empty))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn touching_next_chunk_boundary_does_not_require_that_chunk_loaded() {
        let world = loaded_world(ChunkPos::new(0, 0), SOLID);
        let full = CollisionShape::full_cube();
        let query = Aabb::new([15.1, 0.1, 0.1], [16.0, 0.9, 0.9]);
        let obstacles = collect_obstacles(&world, query, |_| Some(&full)).unwrap();
        assert_eq!(obstacles.len(), 1);
        assert_eq!(obstacles[0].min[0], 15.0);
        assert_eq!(obstacles[0].max[0], 16.0);
    }

    #[test]
    fn query_outside_i32_world_coordinates_is_rejected() {
        let world = World::new();
        let query = Aabb::new(
            [i32::MAX as f64 + 1.0, 0.0, 0.0],
            [i32::MAX as f64 + 2.0, 1.0, 1.0],
        );
        assert_eq!(
            collect_obstacles(&world, query, |_| None),
            Err(ObstacleQueryError::QueryOutsideWorldBounds)
        );
    }
}
