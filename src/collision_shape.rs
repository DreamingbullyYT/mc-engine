//! Local-space block collision geometry.
//! Shapes are data-driven foundations only; no vanilla block-state mapping is
//! implied until reference observations are recorded.

use crate::aabb::Aabb;
use crate::world::BlockPos;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShapeError {
    OutOfBlockBounds,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CollisionShape {
    boxes: Vec<Aabb>,
}

impl CollisionShape {
    pub fn empty() -> Self {
        Self { boxes: Vec::new() }
    }

    pub fn full_cube() -> Self {
        Self::from_boxes(vec![Aabb::new([0.0; 3], [1.0; 3])])
            .expect("unit cube is a valid local shape")
    }

    /// Construct from block-local AABBs. Bounds must stay inside [0, 1].
    pub fn from_boxes(boxes: Vec<Aabb>) -> Result<Self, ShapeError> {
        if boxes.iter().any(|aabb| {
            (0..3).any(|axis| {
                aabb.min[axis] < 0.0
                    || aabb.max[axis] > 1.0
                    || !aabb.min[axis].is_finite()
                    || !aabb.max[axis].is_finite()
            })
        }) {
            return Err(ShapeError::OutOfBlockBounds);
        }
        Ok(Self { boxes })
    }

    pub fn boxes(&self) -> &[Aabb] {
        &self.boxes
    }

    /// Translate local geometry into world coordinates for a block position.
    pub fn world_boxes(&self, block: BlockPos) -> Vec<Aabb> {
        let offset = [block.x as f64, block.y as f64, block.z as f64];
        self.boxes
            .iter()
            .map(|aabb| aabb.translated(offset))
            .collect()
    }

    pub fn intersects_world_aabb(&self, block: BlockPos, query: Aabb) -> bool {
        self.world_boxes(block)
            .into_iter()
            .any(|shape_box| shape_box.intersects(query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_cube_occupies_one_block() {
        let shape = CollisionShape::full_cube();
        assert_eq!(shape.boxes().len(), 1);
        assert_eq!(shape.boxes()[0].min, [0.0; 3]);
        assert_eq!(shape.boxes()[0].max, [1.0; 3]);
    }

    #[test]
    fn slab_uses_half_height_and_does_not_collide_above() {
        let slab =
            CollisionShape::from_boxes(vec![Aabb::new([0.0, 0.0, 0.0], [1.0, 0.5, 1.0])]).unwrap();
        assert!(slab.intersects_world_aabb(
            BlockPos::new(4, 2, -3),
            Aabb::new([4.2, 2.4, -2.8], [4.8, 2.6, -2.2])
        ));
        assert!(!slab.intersects_world_aabb(
            BlockPos::new(4, 2, -3),
            Aabb::new([4.2, 2.6, -2.8], [4.8, 2.9, -2.2])
        ));
    }

    #[test]
    fn compound_shape_can_represent_stair_like_geometry() {
        let stairs = CollisionShape::from_boxes(vec![
            Aabb::new([0.0, 0.0, 0.0], [1.0, 0.5, 1.0]),
            Aabb::new([0.0, 0.5, 0.5], [1.0, 1.0, 1.0]),
        ])
        .unwrap();
        assert_eq!(stairs.boxes().len(), 2);
        assert!(stairs.intersects_world_aabb(
            BlockPos::new(0, 0, 0),
            Aabb::new([0.2, 0.75, 0.7], [0.8, 0.9, 0.9])
        ));
        assert!(!stairs.intersects_world_aabb(
            BlockPos::new(0, 0, 0),
            Aabb::new([0.2, 0.75, 0.1], [0.8, 0.9, 0.4])
        ));
    }

    #[test]
    fn empty_shape_never_intersects() {
        let shape = CollisionShape::empty();
        assert!(
            !shape.intersects_world_aabb(BlockPos::new(0, 0, 0), Aabb::new([0.1; 3], [0.9; 3]))
        );
    }

    #[test]
    fn local_boxes_outside_block_are_rejected() {
        assert_eq!(
            CollisionShape::from_boxes(vec![Aabb::new([0.0; 3], [1.0, 1.1, 1.0])]),
            Err(ShapeError::OutOfBlockBounds)
        );
    }
    #[test]
    fn local_shapes_reject_negative_and_non_finite_coordinates() {
        assert_eq!(
            CollisionShape::from_boxes(vec![Aabb::new([-0.01, 0.0, 0.0], [1.0; 3])]),
            Err(ShapeError::OutOfBlockBounds)
        );
        assert_eq!(
            CollisionShape::from_boxes(vec![Aabb::new([0.0; 3], [f64::INFINITY, 1.0, 1.0])]),
            Err(ShapeError::OutOfBlockBounds)
        );
        assert_eq!(
            CollisionShape::from_boxes(vec![Aabb::new([f64::NAN; 3], [1.0; 3])]),
            Err(ShapeError::OutOfBlockBounds)
        );
    }

    #[test]
    fn fixture_sanity_vectors_load_and_validate_local_shape_geometry() {
        const FIXTURES: &str =
            include_str!("../tests/fixtures/collision_shapes/geometry_sanity_v1.txt");

        for line in FIXTURES
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
        {
            let fields: Vec<_> = line.split('|').collect();
            assert_eq!(fields.len(), 3, "fixture row: {line}");
            let expected_box_count: usize = fields[1].parse().expect("valid box count");
            let boxes = if fields[2].is_empty() {
                Vec::new()
            } else {
                fields[2]
                    .split(';')
                    .map(|raw_box| {
                        let coordinates: Vec<f64> = raw_box
                            .split(',')
                            .map(|coordinate| coordinate.parse().expect("valid coordinate"))
                            .collect();
                        assert_eq!(coordinates.len(), 6, "fixture box: {raw_box}");
                        Aabb::new(
                            [coordinates[0], coordinates[1], coordinates[2]],
                            [coordinates[3], coordinates[4], coordinates[5]],
                        )
                    })
                    .collect()
            };
            let shape = CollisionShape::from_boxes(boxes).expect("fixture bounds are valid");
            assert_eq!(
                shape.boxes().len(),
                expected_box_count,
                "fixture {}",
                fields[0]
            );
        }
    }

    #[test]
    fn fixture_sanity_vectors_match_expected_geometry() {
        const FIXTURES: &str =
            include_str!("../tests/fixtures/collision_shapes/geometry_sanity_v1.txt");
        let find = |name: &str| {
            FIXTURES
                .lines()
                .find(|line| line.starts_with(&format!("{name}|")))
                .expect("fixture exists")
                .split('|')
                .nth(2)
                .expect("boxes column")
        };

        assert_eq!(find("empty"), "");
        assert_eq!(find("full_cube"), "0,0,0,1,1,1");
        assert_eq!(find("bottom_slab"), "0,0,0,1,0.5,1");
        assert_eq!(find("two_box_stair_test"), "0,0,0,1,0.5,1;0,0.5,0.5,1,1,1");
    }
}
