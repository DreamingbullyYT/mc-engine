//! Axis-aligned bounding-box primitives for collision and block selection.
//! Independent math only; exact vanilla collision rules are tracked separately.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    pub fn new(min: [f64; 3], max: [f64; 3]) -> Self {
        assert!(
            min.iter().zip(max.iter()).all(|(a, b)| a <= b),
            "AABB min must not exceed max"
        );
        Self { min, max }
    }

    pub fn translated(self, delta: [f64; 3]) -> Self {
        Self::new(
            [
                self.min[0] + delta[0],
                self.min[1] + delta[1],
                self.min[2] + delta[2],
            ],
            [
                self.max[0] + delta[0],
                self.max[1] + delta[1],
                self.max[2] + delta[2],
            ],
        )
    }

    /// Strict overlap: touching faces are not considered intersecting.
    pub fn intersects(self, other: Self) -> bool {
        (0..3).all(|axis| self.max[axis] > other.min[axis] && self.min[axis] < other.max[axis])
    }

    pub fn contains(self, point: [f64; 3]) -> bool {
        (0..3).all(|axis| point[axis] >= self.min[axis] && point[axis] <= self.max[axis])
    }

    pub fn size(self) -> [f64; 3] {
        [
            self.max[0] - self.min[0],
            self.max[1] - self.min[1],
            self.max[2] - self.min[2],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "AABB min must not exceed max")]
    fn constructor_rejects_nan_bounds() {
        Aabb::new([f64::NAN, 0.0, 0.0], [1.0, 1.0, 1.0]);
    }

    #[test]
    #[should_panic(expected = "AABB min must not exceed max")]
    fn constructor_rejects_reversed_bounds() {
        Aabb::new([1.0, 0.0, 0.0], [0.0, 1.0, 1.0]);
    }

    #[test]
    fn touching_faces_do_not_overlap_but_positive_overlap_does() {
        let unit = Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        assert!(!unit.intersects(Aabb::new([1.0, 0.0, 0.0], [2.0, 1.0, 1.0])));
        assert!(unit.intersects(Aabb::new([0.999, 0.0, 0.0], [2.0, 1.0, 1.0])));
    }

    #[test]
    fn translation_preserves_size_and_moves_bounds() {
        let box3 = Aabb::new([-1.0, 0.0, 2.0], [1.0, 2.0, 4.0]);
        let moved = box3.translated([3.0, -2.0, 0.5]);
        assert_eq!(moved.min, [2.0, -2.0, 2.5]);
        assert_eq!(moved.max, [4.0, 0.0, 4.5]);
        assert_eq!(moved.size(), box3.size());
    }

    #[test]
    fn point_containment_includes_boundary() {
        let box3 = Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        assert!(box3.contains([0.0, 0.5, 1.0]));
        assert!(!box3.contains([1.001, 0.5, 0.5]));
    }
}
