//! Generic swept-AABB movement against a supplied set of obstacle boxes.
//! This is a geometry primitive, not yet Minecraft's exact entity movement
//! ordering, step-height, border, fluid, or unloaded-chunk behavior.

use crate::aabb::Aabb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementResult {
    pub bounds: Aabb,
    pub applied: [f64; 3],
    pub collided: [bool; 3],
}

/// Resolve movement one axis at a time (Y, X, Z), preserving motion on free axes.
/// Obstacles must be world-space collision boxes gathered by the caller.
pub fn resolve_movement(bounds: Aabb, requested: [f64; 3], obstacles: &[Aabb]) -> MovementResult {
    let mut bounds = bounds;
    let mut applied = [0.0; 3];
    let mut collided = [false; 3];

    for axis in [1, 0, 2] {
        let mut movement = requested[axis];
        if !movement.is_finite() {
            movement = 0.0;
            collided[axis] = true;
        }

        for obstacle in obstacles {
            if (0..3).any(|other| {
                other != axis
                    && (bounds.max[other] <= obstacle.min[other]
                        || bounds.min[other] >= obstacle.max[other])
            }) {
                continue;
            }

            if movement > 0.0 && bounds.max[axis] <= obstacle.min[axis] {
                movement = movement.min(obstacle.min[axis] - bounds.max[axis]);
            } else if movement < 0.0 && bounds.min[axis] >= obstacle.max[axis] {
                movement = movement.max(obstacle.max[axis] - bounds.min[axis]);
            }
        }

        collided[axis] = collided[axis] || movement != requested[axis];
        applied[axis] = movement;
        let mut delta = [0.0; 3];
        delta[axis] = movement;
        bounds = bounds.translated(delta);
    }

    MovementResult {
        bounds,
        applied,
        collided,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_at(min: [f64; 3], max: [f64; 3]) -> Aabb {
        Aabb::new(min, max)
    }

    #[test]
    fn downward_motion_stops_at_floor() {
        let player = box_at([0.2, 1.0, 0.2], [0.8, 2.8, 0.8]);
        let floor = box_at([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        let result = resolve_movement(player, [0.0, -2.0, 0.0], &[floor]);
        assert_eq!(result.applied, [0.0, 0.0, 0.0]);
        assert!(result.collided[1]);
        assert_eq!(result.bounds.min[1], 1.0);
    }

    #[test]
    fn horizontal_motion_stops_at_wall() {
        let player = box_at([0.0, 0.0, 0.0], [0.6, 1.8, 0.6]);
        let wall = box_at([1.0, 0.0, 0.0], [2.0, 2.0, 1.0]);
        let result = resolve_movement(player, [1.0, 0.0, 0.0], &[wall]);
        assert!((result.applied[0] - 0.4).abs() < 1e-9);
        assert!(result.collided[0]);
        assert!((result.bounds.max[0] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn diagonal_motion_slides_along_wall() {
        let player = box_at([0.0, 0.0, 0.0], [0.6, 1.8, 0.6]);
        let wall = box_at([1.0, 0.0, -1.0], [2.0, 2.0, 2.0]);
        let result = resolve_movement(player, [1.0, 0.0, 0.5], &[wall]);
        assert!((result.applied[0] - 0.4).abs() < 1e-9);
        assert_eq!(result.applied[2], 0.5);
        assert!(result.collided[0]);
        assert!(!result.collided[2]);
    }

    #[test]
    fn negative_motion_clamps_against_negative_side_wall() {
        let player = box_at([-0.6, 0.0, 0.0], [0.0, 1.8, 0.6]);
        let wall = box_at([-1.5, 0.0, 0.0], [-1.0, 2.0, 1.0]);
        let result = resolve_movement(player, [-1.0, 0.0, 0.0], &[wall]);
        assert!((result.applied[0] + 0.4).abs() < 1e-9);
        assert!(result.collided[0]);
    }

    #[test]
    fn no_obstacles_preserves_requested_motion() {
        let player = box_at([0.0, 0.0, 0.0], [0.6, 1.8, 0.6]);
        let result = resolve_movement(player, [0.25, -0.5, 1.0], &[]);
        assert_eq!(result.applied, [0.25, -0.5, 1.0]);
        assert_eq!(result.bounds.min, [0.25, -0.5, 1.0]);
        assert_eq!(result.collided, [false; 3]);
    }
}
