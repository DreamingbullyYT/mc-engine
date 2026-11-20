//! State-to-collision-shape lookup. Vanilla mappings are intentionally kept
//! separate and must be populated from validated reference data.
use std::collections::{HashMap, hash_map::Entry};

use crate::collision_shape::CollisionShape;
use crate::world::BlockStateId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShapeRegistryError {
    DuplicateState,
}

#[derive(Debug, Default)]
pub struct CollisionShapeRegistry {
    shapes: HashMap<BlockStateId, CollisionShape>,
}

impl CollisionShapeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a shape for a state. Empty shapes are explicit valid entries.
    pub fn register(
        &mut self,
        state: BlockStateId,
        shape: CollisionShape,
    ) -> Result<(), ShapeRegistryError> {
        match self.shapes.entry(state) {
            Entry::Vacant(entry) => {
                entry.insert(shape);
                Ok(())
            }
            Entry::Occupied(_) => Err(ShapeRegistryError::DuplicateState),
        }
    }

    pub fn get(&self, state: BlockStateId) -> Option<&CollisionShape> {
        self.shapes.get(&state)
    }

    pub fn len(&self) -> usize {
        self.shapes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_distinguishes_unregistered_and_explicit_empty_shapes() {
        let mut registry = CollisionShapeRegistry::new();
        let air = BlockStateId(0);
        let stone = BlockStateId(1);
        registry.register(air, CollisionShape::empty()).unwrap();
        registry
            .register(stone, CollisionShape::full_cube())
            .unwrap();

        assert!(registry.get(air).unwrap().boxes().is_empty());
        assert_eq!(registry.get(stone).unwrap().boxes().len(), 1);
        assert_eq!(registry.get(BlockStateId(2)), None);
    }

    #[test]
    fn duplicate_state_registration_is_rejected() {
        let mut registry = CollisionShapeRegistry::new();
        let state = BlockStateId(7);
        registry.register(state, CollisionShape::empty()).unwrap();
        assert_eq!(
            registry.register(state, CollisionShape::full_cube()),
            Err(ShapeRegistryError::DuplicateState)
        );
        assert_eq!(registry.get(state).unwrap().boxes().len(), 0);
    }
}
