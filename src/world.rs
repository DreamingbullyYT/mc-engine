//! Minimal authoritative world state. This is an internal storage layout, not a
//! claim about vanilla's serialization or palette implementation.

use std::collections::HashMap;

use crate::world_coords::{chunk_coord, local_coord};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub fn chunk(self) -> ChunkPos {
        ChunkPos {
            x: chunk_coord(self.x),
            z: chunk_coord(self.z),
        }
    }

    pub fn local_x(self) -> u8 {
        local_coord(self.x)
    }

    pub fn local_z(self) -> u8 {
        local_coord(self.z)
    }
}

impl ChunkPos {
    pub const fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }
}

/// Opaque registry value. The world storage does not assume a particular
/// registry numbering or that ID zero represents air.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BlockStateId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BlockLookup {
    Unloaded,
    Known(BlockStateId),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct SectionBlockKey {
    section_y: i32,
    index: u16,
}

#[derive(Debug)]
struct Chunk {
    default_state: BlockStateId,
    overrides: HashMap<SectionBlockKey, BlockStateId>,
}

impl Chunk {
    fn new(default_state: BlockStateId) -> Self {
        Self {
            default_state,
            overrides: HashMap::new(),
        }
    }

    fn get(&self, pos: BlockPos) -> BlockStateId {
        let key = key_for(pos);
        self.overrides
            .get(&key)
            .copied()
            .unwrap_or(self.default_state)
    }

    fn set(&mut self, pos: BlockPos, state: BlockStateId) {
        let key = key_for(pos);
        if state == self.default_state {
            self.overrides.remove(&key);
        } else {
            self.overrides.insert(key, state);
        }
    }
}

fn key_for(pos: BlockPos) -> SectionBlockKey {
    let local_y = pos.y.rem_euclid(16) as u16;
    // Internal dense section ordering: Y-major, then Z, then X.
    // This is not yet validated against vanilla serialization.
    let index = (local_y << 8) | ((pos.local_z() as u16) << 4) | pos.local_x() as u16;
    SectionBlockKey {
        section_y: pos.y.div_euclid(16),
        index,
    }
}

#[derive(Debug, Default)]
pub struct World {
    chunks: HashMap<ChunkPos, Chunk>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplyResult {
    ChunkLoaded,
    ChunkUnloaded,
    BlockUpdated,
    IgnoredUnloadedBlock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorldEvent {
    ChunkLoaded {
        position: ChunkPos,
        default_state: BlockStateId,
    },
    ChunkUnloaded {
        position: ChunkPos,
    },
    BlockSet {
        position: BlockPos,
        state: BlockStateId,
    },
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply one explicit state-change event. Loading/unloading policy belongs
    /// to the event source, not to World.
    pub fn apply(&mut self, event: WorldEvent) -> ApplyResult {
        match event {
            WorldEvent::ChunkLoaded {
                position,
                default_state,
            } => {
                self.chunks.insert(position, Chunk::new(default_state));
                ApplyResult::ChunkLoaded
            }
            WorldEvent::ChunkUnloaded { position } => {
                self.chunks.remove(&position);
                ApplyResult::ChunkUnloaded
            }
            WorldEvent::BlockSet { position, state } => {
                if let Some(chunk) = self.chunks.get_mut(&position.chunk()) {
                    chunk.set(position, state);
                    ApplyResult::BlockUpdated
                } else {
                    ApplyResult::IgnoredUnloadedBlock
                }
            }
        }
    }

    pub fn get_block(&self, position: BlockPos) -> BlockLookup {
        match self.chunks.get(&position.chunk()) {
            Some(chunk) => BlockLookup::Known(chunk.get(position)),
            None => BlockLookup::Unloaded,
        }
    }

    pub fn is_chunk_loaded(&self, position: ChunkPos) -> bool {
        self.chunks.contains_key(&position)
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: BlockStateId = BlockStateId(1);
    const STONE: BlockStateId = BlockStateId(42);
    const DIRT: BlockStateId = BlockStateId(7);

    #[test]
    fn chunk_coordinates_and_local_positions_handle_negative_edges() {
        let cases = [
            (BlockPos::new(-17, 0, -1), ChunkPos::new(-2, -1), 15, 15),
            (BlockPos::new(-16, 0, 0), ChunkPos::new(-1, 0), 0, 0),
            (BlockPos::new(-1, 0, 15), ChunkPos::new(-1, 0), 15, 15),
            (BlockPos::new(16, 0, 16), ChunkPos::new(1, 1), 0, 0),
        ];

        for (block, expected_chunk, expected_x, expected_z) in cases {
            assert_eq!(block.chunk(), expected_chunk);
            assert_eq!(block.local_x(), expected_x);
            assert_eq!(block.local_z(), expected_z);
        }
    }

    #[test]
    fn loaded_chunk_returns_its_default_state() {
        let mut world = World::new();
        let chunk = ChunkPos::new(-1, 2);
        world.apply(WorldEvent::ChunkLoaded {
            position: chunk,
            default_state: DEFAULT,
        });

        assert_eq!(
            world.get_block(BlockPos::new(-1, 80, 32)),
            BlockLookup::Known(DEFAULT)
        );
    }

    #[test]
    fn block_override_can_be_set_and_reset_to_chunk_default() {
        let mut world = World::new();
        let chunk = ChunkPos::new(0, 0);
        let pos = BlockPos::new(2, -17, 3);
        world.apply(WorldEvent::ChunkLoaded {
            position: chunk,
            default_state: DEFAULT,
        });

        assert_eq!(
            world.apply(WorldEvent::BlockSet {
                position: pos,
                state: STONE,
            }),
            ApplyResult::BlockUpdated
        );
        assert_eq!(world.get_block(pos), BlockLookup::Known(STONE));

        world.apply(WorldEvent::BlockSet {
            position: pos,
            state: DEFAULT,
        });
        assert_eq!(world.get_block(pos), BlockLookup::Known(DEFAULT));
    }

    #[test]
    fn unloaded_chunk_is_distinct_and_updates_do_not_load_it() {
        let mut world = World::new();
        let pos = BlockPos::new(-32, 0, 5);

        assert_eq!(world.get_block(pos), BlockLookup::Unloaded);
        assert_eq!(
            world.apply(WorldEvent::BlockSet {
                position: pos,
                state: STONE,
            }),
            ApplyResult::IgnoredUnloadedBlock
        );
        assert_eq!(world.loaded_chunk_count(), 0);
    }

    #[test]
    fn chunk_unload_removes_data_and_reload_uses_new_default() {
        let mut world = World::new();
        let chunk = ChunkPos::new(1, 1);
        let pos = BlockPos::new(16, 5, 16);

        world.apply(WorldEvent::ChunkLoaded {
            position: chunk,
            default_state: DEFAULT,
        });
        world.apply(WorldEvent::BlockSet {
            position: pos,
            state: DIRT,
        });
        assert_eq!(world.get_block(pos), BlockLookup::Known(DIRT));

        world.apply(WorldEvent::ChunkUnloaded { position: chunk });
        assert_eq!(world.get_block(pos), BlockLookup::Unloaded);

        world.apply(WorldEvent::ChunkLoaded {
            position: chunk,
            default_state: STONE,
        });
        assert_eq!(world.get_block(pos), BlockLookup::Known(STONE));
    }

    #[test]
    fn block_updates_route_to_correct_chunk_at_negative_boundary() {
        let mut world = World::new();
        world.apply(WorldEvent::ChunkLoaded {
            position: ChunkPos::new(-1, 0),
            default_state: DEFAULT,
        });

        let pos = BlockPos::new(-1, 0, 0);
        world.apply(WorldEvent::BlockSet {
            position: pos,
            state: DIRT,
        });
        assert_eq!(world.get_block(pos), BlockLookup::Known(DIRT));
        assert_eq!(
            world.get_block(BlockPos::new(0, 0, 0)),
            BlockLookup::Unloaded
        );
    }
}
