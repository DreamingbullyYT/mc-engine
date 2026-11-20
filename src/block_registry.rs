//! Registry foundation for named blocks. IDs are runtime-local and registration
//! order is deterministic for a given input; this is not the vanilla registry.

use std::collections::HashMap;

use crate::world::BlockStateId;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BlockId(pub u32);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockDefinition {
    pub identifier: String,
    pub default_state: BlockStateId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterError {
    InvalidIdentifier,
    DuplicateIdentifier,
    CapacityExceeded,
}

#[derive(Debug, Default)]
pub struct BlockRegistry {
    definitions: Vec<BlockDefinition>,
    by_identifier: HashMap<String, BlockId>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        identifier: impl Into<String>,
        default_state: BlockStateId,
    ) -> Result<BlockId, RegisterError> {
        let identifier = identifier.into();
        if !is_valid_identifier(&identifier) {
            return Err(RegisterError::InvalidIdentifier);
        }
        if self.by_identifier.contains_key(&identifier) {
            return Err(RegisterError::DuplicateIdentifier);
        }
        let raw_id =
            u32::try_from(self.definitions.len()).map_err(|_| RegisterError::CapacityExceeded)?;
        let id = BlockId(raw_id);
        self.definitions.push(BlockDefinition {
            identifier: identifier.clone(),
            default_state,
        });
        self.by_identifier.insert(identifier, id);
        Ok(id)
    }

    pub fn id_by_identifier(&self, identifier: &str) -> Option<BlockId> {
        self.by_identifier.get(identifier).copied()
    }

    pub fn definition(&self, id: BlockId) -> Option<&BlockDefinition> {
        self.definitions.get(id.0 as usize)
    }

    pub fn default_state(&self, id: BlockId) -> Option<BlockStateId> {
        self.definition(id).map(|block| block.default_state)
    }

    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}

fn is_valid_identifier(identifier: &str) -> bool {
    let Some((namespace, path)) = identifier.split_once(':') else {
        return false;
    };
    !namespace.is_empty()
        && !path.is_empty()
        && identifier.matches(':').count() == 1
        && namespace.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || byte == b'_'
                || byte == b'-'
                || byte == b'.'
        })
        && path.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || matches!(byte, b'_' | b'-' | b'.' | b'/')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AIR: BlockStateId = BlockStateId(0);
    const STONE: BlockStateId = BlockStateId(1);

    #[test]
    fn registration_assigns_ids_and_lookup_round_trips() {
        let mut registry = BlockRegistry::new();
        let air = registry.register("minecraft:air", AIR).unwrap();
        let stone = registry.register("minecraft:stone", STONE).unwrap();

        assert_eq!(air, BlockId(0));
        assert_eq!(stone, BlockId(1));
        assert_eq!(registry.id_by_identifier("minecraft:stone"), Some(stone));
        assert_eq!(
            registry.definition(stone).unwrap().identifier,
            "minecraft:stone"
        );
        assert_eq!(registry.default_state(stone), Some(STONE));
    }

    #[test]
    fn rejects_duplicate_names_and_invalid_identifiers() {
        let mut registry = BlockRegistry::new();
        registry.register("minecraft:stone", STONE).unwrap();
        assert_eq!(
            registry.register("minecraft:stone", STONE),
            Err(RegisterError::DuplicateIdentifier)
        );
        assert_eq!(
            registry.register("Stone", STONE),
            Err(RegisterError::InvalidIdentifier)
        );
        assert_eq!(
            registry.register("minecraft:", STONE),
            Err(RegisterError::InvalidIdentifier)
        );
        assert_eq!(
            registry.register("minecraft:bad path", STONE),
            Err(RegisterError::InvalidIdentifier)
        );
    }

    #[test]
    fn unknown_block_lookup_is_none() {
        let registry = BlockRegistry::new();
        assert_eq!(registry.id_by_identifier("minecraft:stone"), None);
        assert!(registry.definition(BlockId(9)).is_none());
        assert_eq!(registry.len(), 0);
        assert!(registry.is_empty());
    }
}
