//! Ray-versus-AABB math for block targeting and collision queries.
//! This is a generic geometry primitive; Minecraft's exact targeting rules
//! (including fluids, entity priority, and reach) are not asserted here.

use crate::aabb::Aabb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    /// Distance along the normalized ray.
    pub distance: f64,
    /// World-space hit location.
    pub point: [f64; 3],
    /// Outward face normal. Components are -1, 0, or 1.
    pub normal: [f64; 3],
}

/// Intersect a ray with an AABB. Direction is normalized internally, so
/// max_distance and the returned distance are measured in world units.
/// Returns the nearest non-negative intersection; if the origin is inside,
/// returns the exit intersection. Zero direction and invalid ranges miss.
pub fn raycast_aabb(
    origin: [f64; 3],
    direction: [f64; 3],
    bounds: Aabb,
    max_distance: f64,
) -> Option<RayHit> {
    if !origin.iter().all(|v| v.is_finite())
        || !direction.iter().all(|v| v.is_finite())
        || !max_distance.is_finite()
        || max_distance < 0.0
    {
        return None;
    }

    let length = direction.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length == 0.0 || !length.is_finite() {
        return None;
    }
    let dir = direction.map(|v| v / length);

    let mut near = f64::NEG_INFINITY;
    let mut far = f64::INFINITY;
    let mut near_normal = [0.0; 3];
    let mut far_normal = [0.0; 3];

    for axis in 0..3 {
        if dir[axis] == 0.0 {
            if origin[axis] < bounds.min[axis] || origin[axis] > bounds.max[axis] {
                return None;
            }
            continue;
        }

        let mut t1 = (bounds.min[axis] - origin[axis]) / dir[axis];
        let mut t2 = (bounds.max[axis] - origin[axis]) / dir[axis];
        let mut n1 = [0.0; 3];
        let mut n2 = [0.0; 3];
        n1[axis] = -1.0;
        n2[axis] = 1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            std::mem::swap(&mut n1, &mut n2);
        }

        if t1 > near {
            near = t1;
            near_normal = n1;
        }
        if t2 < far {
            far = t2;
            far_normal = n2;
        }
        if near > far {
            return None;
        }
    }

    let (distance, normal) = if near >= 0.0 {
        (near, near_normal)
    } else {
        (far, far_normal)
    };
    if !distance.is_finite() || distance < 0.0 || distance > max_distance {
        return None;
    }

    Some(RayHit {
        distance,
        point: [
            origin[0] + dir[0] * distance,
            origin[1] + dir[1] * distance,
            origin[2] + dir[2] * distance,
        ],
        normal,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_box() -> Aabb {
        Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0])
    }

    #[test]
    fn ray_hits_front_face_and_reports_world_distance() {
        let hit = raycast_aabb([-2.0, 0.5, 0.5], [4.0, 0.0, 0.0], unit_box(), 3.0).unwrap();
        assert_eq!(hit.distance, 2.0);
        assert_eq!(hit.point, [0.0, 0.5, 0.5]);
        assert_eq!(hit.normal, [-1.0, 0.0, 0.0]);
    }

    #[test]
    fn ray_parallel_outside_slab_misses() {
        assert!(raycast_aabb([-2.0, 2.0, 0.5], [1.0, 0.0, 0.0], unit_box(), 10.0).is_none());
    }

    #[test]
    fn max_distance_is_inclusive() {
        assert!(raycast_aabb([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0], unit_box(), 1.0).is_some());
        assert!(raycast_aabb([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0], unit_box(), 0.999).is_none());
    }

    #[test]
    fn ray_origin_inside_box_hits_exit_face() {
        let hit = raycast_aabb([0.5, 0.5, 0.5], [0.0, 2.0, 0.0], unit_box(), 1.0).unwrap();
        assert_eq!(hit.distance, 0.5);
        assert_eq!(hit.point, [0.5, 1.0, 0.5]);
        assert_eq!(hit.normal, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn zero_direction_and_non_finite_inputs_miss() {
        assert!(raycast_aabb([0.5; 3], [0.0; 3], unit_box(), 5.0).is_none());
        assert!(raycast_aabb([f64::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], unit_box(), 5.0).is_none());
        assert!(raycast_aabb([0.0; 3], [1.0, 0.0, 0.0], unit_box(), f64::INFINITY).is_none());
    }

    #[test]
    fn ray_grazing_box_edge_is_a_hit() {
        let hit = raycast_aabb([-1.0, 1.0, 0.5], [1.0, 0.0, 0.0], unit_box(), 2.0).unwrap();
        assert_eq!(hit.point, [0.0, 1.0, 0.5]);
    }
}
