//! Voxel-grid ray traversal over loaded world blocks.
//! Traversal semantics are an independent foundation; Minecraft block-shape,
//! fluids, entity ordering, and reach rules are not yet modeled.

use crate::world::{BlockLookup, BlockPos, BlockStateId, World};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelHit {
    pub block: BlockPos,
    pub state: BlockStateId,
    pub distance: f64,
    pub point: [f64; 3],
    /// Entered-face normal. Zero when the ray starts in the selected voxel.
    pub face_normal: [i32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoxelRayResult {
    Hit(VoxelHit),
    Unloaded(BlockPos),
    Miss,
}

/// Traverses voxel cells in ray order. The callback decides which known block
/// states are selectable (e.g. caller may exclude air). Unknown/unloaded cells
/// terminate traversal rather than being treated as empty.
/// Direction is normalized; max_distance is in world units.
pub fn raycast_voxels(
    world: &World,
    origin: [f64; 3],
    direction: [f64; 3],
    max_distance: f64,
    mut is_target: impl FnMut(BlockStateId) -> bool,
) -> VoxelRayResult {
    if !origin.iter().all(|v| v.is_finite())
        || !direction.iter().all(|v| v.is_finite())
        || !max_distance.is_finite()
        || max_distance < 0.0
    {
        return VoxelRayResult::Miss;
    }

    let magnitude = direction.iter().map(|v| v * v).sum::<f64>().sqrt();
    if magnitude == 0.0 || !magnitude.is_finite() {
        return VoxelRayResult::Miss;
    }
    let dir = direction.map(|v| v / magnitude);

    let mut cell = match to_block_pos(origin) {
        Some(pos) => pos,
        None => return VoxelRayResult::Miss,
    };
    let step = dir.map(|v| {
        if v > 0.0 {
            1
        } else if v < 0.0 {
            -1
        } else {
            0
        }
    });
    let mut t_delta = [f64::INFINITY; 3];
    let mut t_max = [f64::INFINITY; 3];
    for axis in 0..3 {
        if step[axis] != 0 {
            t_delta[axis] = 1.0 / dir[axis].abs();
            let boundary = if step[axis] > 0 {
                cell_component(cell, axis) as f64 + 1.0
            } else {
                cell_component(cell, axis) as f64
            };
            t_max[axis] = (boundary - origin[axis]) / dir[axis];
            // Floating-point roundoff can produce a tiny negative entry at
            // a boundary; clamp it to zero to avoid stepping backward.
            t_max[axis] = t_max[axis].max(0.0);
        }
    }

    let mut distance = 0.0;
    let mut normal = [0; 3];
    loop {
        if distance > max_distance {
            return VoxelRayResult::Miss;
        }
        match world.get_block(cell) {
            BlockLookup::Unloaded => return VoxelRayResult::Unloaded(cell),
            BlockLookup::Known(state) if is_target(state) => {
                return VoxelRayResult::Hit(VoxelHit {
                    block: cell,
                    state,
                    distance,
                    point: [
                        origin[0] + dir[0] * distance,
                        origin[1] + dir[1] * distance,
                        origin[2] + dir[2] * distance,
                    ],
                    face_normal: normal,
                });
            }
            BlockLookup::Known(_) => {}
        }

        let axis = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
            0
        } else if t_max[1] <= t_max[2] {
            1
        } else {
            2
        };
        distance = t_max[axis];
        if !distance.is_finite() || distance > max_distance {
            return VoxelRayResult::Miss;
        }
        let next = match add_step(cell, axis, step[axis]) {
            Some(pos) => pos,
            None => return VoxelRayResult::Miss,
        };
        cell = next;
        normal = [0; 3];
        normal[axis] = -step[axis];
        t_max[axis] += t_delta[axis];
    }
}

fn to_block_pos(position: [f64; 3]) -> Option<BlockPos> {
    let coords = position.map(f64::floor);
    if coords.iter().any(|v| *v < i32::MIN as f64 || *v > i32::MAX as f64) {
        return None;
    }
    Some(BlockPos::new(
        coords[0] as i32,
        coords[1] as i32,
        coords[2] as i32,
    ))
}

fn cell_component(pos: BlockPos, axis: usize) -> i32 {
    match axis {
        0 => pos.x,
        1 => pos.y,
        _ => pos.z,
    }
}

fn add_step(pos: BlockPos, axis: usize, step: i32) -> Option<BlockPos> {
    match axis {
        0 => Some(BlockPos::new(pos.x.checked_add(step)?, pos.y, pos.z)),
        1 => Some(BlockPos::new(pos.x, pos.y.checked_add(step)?, pos.z)),
        _ => Some(BlockPos::new(pos.x, pos.y, pos.z.checked_add(step)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{ChunkPos, WorldEvent};

    const AIR: BlockStateId = BlockStateId(0);
    const STONE: BlockStateId = BlockStateId(5);

    fn world_with_chunks(chunks: &[ChunkPos]) -> World {
        let mut world = World::new();
        for &position in chunks {
            world.apply(WorldEvent::ChunkLoaded {
                position,
                default_state: AIR,
            });
        }
        world
    }

    #[test]
    fn traverses_empty_voxels_and_hits_block_with_entry_face() {
        let mut world = world_with_chunks(&[ChunkPos::new(0, 0)]);
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(3, 1, 0),
            state: STONE,
        });
        let result = raycast_voxels(
            &world,
            [0.5, 1.5, 0.5],
            [1.0, 0.0, 0.0],
            5.0,
            |s| s == STONE,
        );
        let VoxelRayResult::Hit(hit) = result else { panic!("expected hit") };
        assert_eq!(hit.block, BlockPos::new(3, 1, 0));
        assert_eq!(hit.distance, 2.5);
        assert_eq!(hit.point, [3.0, 1.5, 0.5]);
        assert_eq!(hit.face_normal, [-1, 0, 0]);
    }

    #[test]
    fn negative_direction_and_negative_coordinates_work() {
        let mut world = world_with_chunks(&[ChunkPos::new(-1, 0), ChunkPos::new(0, 0)]);
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(-2, 0, 0),
            state: STONE,
        });
        let result = raycast_voxels(
            &world,
            [0.25, 0.5, 0.5],
            [-1.0, 0.0, 0.0],
            4.0,
            |s| s == STONE,
        );
        let VoxelRayResult::Hit(hit) = result else { panic!("expected hit") };
        assert_eq!(hit.block, BlockPos::new(-2, 0, 0));
        assert_eq!(hit.face_normal, [1, 0, 0]);
        assert!((hit.distance - 1.25).abs() < 1e-12);
    }

    #[test]
    fn unloaded_chunk_stops_traversal() {
        let world = world_with_chunks(&[ChunkPos::new(0, 0)]);
        assert_eq!(
            raycast_voxels(&world, [15.5, 0.5, 0.5], [1.0, 0.0, 0.0], 4.0, |_| false),
            VoxelRayResult::Unloaded(BlockPos::new(16, 0, 0))
        );
    }

    #[test]
    fn range_and_invalid_input_return_miss() {
        let world = world_with_chunks(&[ChunkPos::new(0, 0)]);
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(3, 0, 0),
            state: STONE,
        });
        assert_eq!(
            raycast_voxels(&world, [0.5, 0.5, 0.5], [1.0, 0.0, 0.0], 2.0, |_| true),
            VoxelRayResult::Miss
        );
        assert_eq!(
            raycast_voxels(&world, [f64::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], 2.0, |_| true),
            VoxelRayResult::Miss
        );
    }

    #[test]
    fn ray_starting_inside_target_reports_zero_distance() {
        let world = world_with_chunks(&[ChunkPos::new(0, 0)]);
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(0, 0, 0),
            state: STONE,
        });
        let VoxelRayResult::Hit(hit) = raycast_voxels(
            &world,
            [0.5; 3],
            [0.0, 1.0, 0.0],
            2.0,
            |_| true,
        ) else {
            panic!("expected hit")
        };
        assert_eq!(hit.distance, 0.0);
        assert_eq!(hit.face_normal, [0, 0, 0]);
    }
}
