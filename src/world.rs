//! Minimal authoritative world state. This is an internal storage layout, not a
//! claim about vanilla's serialization or palette implementation.

use std::{collections::HashMap, sync::Arc};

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

const SECTION_VOLUME: usize = 16 * 16 * 16;
const SPARSE_TO_DENSE_THRESHOLD: usize = 512;

/// Section storage adapts to occupancy: sparse edits stay in a small map,
/// while dense sections use one contiguous state array for cache-friendly reads.
#[derive(Clone, Debug)]
enum SectionStorage {
    Sparse(HashMap<u16, BlockStateId>),
    Dense(Arc<[BlockStateId; SECTION_VOLUME]>),
}

#[derive(Clone, Debug)]
struct ChunkSection {
    default_state: BlockStateId,
    storage: SectionStorage,
    non_default_count: usize,
    generation: u64,
}

impl ChunkSection {
    fn new(default_state: BlockStateId) -> Self {
        Self {
            default_state,
            storage: SectionStorage::Sparse(HashMap::new()),
            non_default_count: 0,
            generation: 0,
        }
    }

    fn get(&self, index: u16) -> BlockStateId {
        match &self.storage {
            SectionStorage::Sparse(overrides) => {
                overrides.get(&index).copied().unwrap_or(self.default_state)
            }
            SectionStorage::Dense(states) => states[index as usize],
        }
    }

    fn set(&mut self, index: u16, state: BlockStateId) {
        let old = self.get(index);
        if old == state {
            return;
        }
        self.generation = self.generation.wrapping_add(1);

        if old == self.default_state {
            self.non_default_count += 1;
        } else if state == self.default_state {
            self.non_default_count -= 1;
        }

        match &mut self.storage {
            SectionStorage::Sparse(overrides) => {
                if state == self.default_state {
                    overrides.remove(&index);
                } else {
                    overrides.insert(index, state);
                }
            }
            SectionStorage::Dense(states) => Arc::make_mut(states)[index as usize] = state,
        }

        if matches!(&self.storage, SectionStorage::Sparse(_))
            && self.non_default_count > SPARSE_TO_DENSE_THRESHOLD
        {
            self.promote_to_dense();
        } else if matches!(&self.storage, SectionStorage::Dense(_))
            && self.non_default_count <= SPARSE_TO_DENSE_THRESHOLD
        {
            self.demote_to_sparse();
        }
    }

    fn promote_to_dense(&mut self) {
        let SectionStorage::Sparse(overrides) = &self.storage else {
            return;
        };
        let mut states = [self.default_state; SECTION_VOLUME];
        for (&index, &state) in overrides {
            states[index as usize] = state;
        }
        self.storage = SectionStorage::Dense(Arc::new(states));
    }

    fn demote_to_sparse(&mut self) {
        let SectionStorage::Dense(states) = &self.storage else {
            return;
        };
        let overrides = states
            .iter()
            .enumerate()
            .filter_map(|(index, &state)| {
                (state != self.default_state).then_some((index as u16, state))
            })
            .collect();
        self.storage = SectionStorage::Sparse(overrides);
    }

    fn is_empty(&self) -> bool {
        self.non_default_count == 0
    }

    #[cfg(test)]
    fn is_dense(&self) -> bool {
        matches!(self.storage, SectionStorage::Dense(_))
    }

    #[cfg(test)]
    fn override_count(&self) -> usize {
        self.non_default_count
    }
}

/// Read-only, owned section data suitable for handing to a background mesh job.
/// It retains the same sparse/dense representation instead of expanding every
/// section into a 4096-entry array at snapshot time.
#[derive(Clone, Debug)]
pub struct BlockSectionSnapshot {
    default_state: BlockStateId,
    storage: SectionStorage,
    non_default_count: usize,
    generation: u64,
}

impl BlockSectionSnapshot {
    fn from_section(section: &ChunkSection) -> Self {
        Self {
            default_state: section.default_state,
            storage: section.storage.clone(),
            non_default_count: section.non_default_count,
            generation: section.generation,
        }
    }

    fn empty(default_state: BlockStateId) -> Self {
        Self {
            default_state,
            storage: SectionStorage::Sparse(HashMap::new()),
            non_default_count: 0,
            generation: 0,
        }
    }

    /// Reads a section-local state. Coordinates outside 0..16 return None.
    pub fn get_local(&self, x: u8, y: u8, z: u8) -> Option<BlockStateId> {
        if x >= 16 || y >= 16 || z >= 16 {
            return None;
        }
        self.get_index(local_index(x, y, z))
    }

    /// Reads the internal Y-major, then Z, then X index (0..4096).
    pub fn get_index(&self, index: usize) -> Option<BlockStateId> {
        if index >= SECTION_VOLUME {
            return None;
        }
        Some(match &self.storage {
            SectionStorage::Sparse(overrides) => overrides
                .get(&(index as u16))
                .copied()
                .unwrap_or(self.default_state),
            SectionStorage::Dense(states) => states[index],
        })
    }

    /// Iterates only states differing from the section's default.
    pub fn for_each_non_default(&self, mut visit: impl FnMut(u16, BlockStateId)) {
        match &self.storage {
            SectionStorage::Sparse(overrides) => {
                for (&index, &state) in overrides {
                    visit(index, state);
                }
            }
            SectionStorage::Dense(states) => {
                for (index, &state) in states.iter().enumerate() {
                    if state != self.default_state {
                        visit(index as u16, state);
                    }
                }
            }
        }
    }

    pub const fn default_state(&self) -> BlockStateId {
        self.default_state
    }

    pub const fn non_default_count(&self) -> usize {
        self.non_default_count
    }

    /// Monotonically changing section version (wrapping at `u64::MAX`).
    pub const fn generation(&self) -> u64 {
        self.generation
    }
}

#[derive(Debug)]
struct Chunk {
    default_state: BlockStateId,
    sections: HashMap<i32, ChunkSection>,
}

impl Chunk {
    fn new(default_state: BlockStateId) -> Self {
        Self {
            default_state,
            sections: HashMap::new(),
        }
    }

    fn get(&self, pos: BlockPos) -> BlockStateId {
        let (section_y, index) = section_key(pos);
        self.sections
            .get(&section_y)
            .map(|section| section.get(index))
            .unwrap_or(self.default_state)
    }

    fn set(&mut self, pos: BlockPos, state: BlockStateId) {
        let (section_y, index) = section_key(pos);
        if state == self.default_state {
            let should_remove = if let Some(section) = self.sections.get_mut(&section_y) {
                section.set(index, state);
                section.is_empty()
            } else {
                false
            };
            if should_remove {
                self.sections.remove(&section_y);
            }
        } else {
            self.sections
                .entry(section_y)
                .or_insert_with(|| ChunkSection::new(self.default_state))
                .set(index, state);
        }
    }
}

fn local_index(x: u8, y: u8, z: u8) -> usize {
    ((y as usize) << 8) | ((z as usize) << 4) | x as usize
}

fn section_key(pos: BlockPos) -> (i32, u16) {
    let local_y = pos.y.rem_euclid(16) as u16;
    // Internal section index: Y-major, then Z, then X. This is not validated
    // against vanilla serialization or its packed palette format.
    let index = (local_y << 8) | ((pos.local_z() as u16) << 4) | pos.local_x() as u16;
    (pos.y.div_euclid(16), index)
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

    /// Copies the section's current storage into a read-only mesh-job snapshot.
    /// A loaded chunk returns a snapshot even when the section is implicit/default.
    pub fn section_snapshot(
        &self,
        position: ChunkPos,
        section_y: i32,
    ) -> Option<BlockSectionSnapshot> {
        let chunk = self.chunks.get(&position)?;
        Some(chunk.sections.get(&section_y).map_or_else(
            || BlockSectionSnapshot::empty(chunk.default_state),
            BlockSectionSnapshot::from_section,
        ))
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
    fn section_storage_promotes_after_sparse_threshold_and_reads_dense_data() {
        let mut section = ChunkSection::new(DEFAULT);
        for i in 0..=SPARSE_TO_DENSE_THRESHOLD {
            section.set(i as u16, STONE);
        }
        assert!(section.is_dense());
        assert_eq!(section.override_count(), SPARSE_TO_DENSE_THRESHOLD + 1);
        for i in 0..=SPARSE_TO_DENSE_THRESHOLD {
            assert_eq!(section.get(i as u16), STONE);
        }
        assert_eq!(section.get((SPARSE_TO_DENSE_THRESHOLD + 1) as u16), DEFAULT);
    }

    #[test]
    fn section_storage_demotes_after_density_drops_and_reclaims_empty_section() {
        let mut section = ChunkSection::new(DEFAULT);
        for i in 0..=SPARSE_TO_DENSE_THRESHOLD {
            section.set(i as u16, STONE);
        }
        assert!(section.is_dense());

        for i in 1..=SPARSE_TO_DENSE_THRESHOLD {
            section.set(i as u16, DEFAULT);
        }
        assert!(!section.is_dense());
        assert_eq!(section.override_count(), 1);
        assert_eq!(section.get(0), STONE);

        section.set(0, DEFAULT);
        assert!(section.is_empty());
        assert_eq!(section.override_count(), 0);
    }

    #[test]
    fn section_snapshot_preserves_default_and_override_states() {
        let mut world = World::new();
        let chunk = ChunkPos::new(-1, 2);
        world.apply(WorldEvent::ChunkLoaded {
            position: chunk,
            default_state: DEFAULT,
        });
        let section_y = -2;
        let pos = BlockPos::new(-1, -17, 33);
        world.apply(WorldEvent::BlockSet {
            position: pos,
            state: STONE,
        });

        let snapshot = world.section_snapshot(chunk, section_y).unwrap();
        assert_eq!(snapshot.default_state(), DEFAULT);
        assert_eq!(snapshot.non_default_count(), 1);
        assert_eq!(snapshot.generation(), 1);
        assert_eq!(snapshot.get_local(15, 15, 1), Some(STONE));
        assert_eq!(snapshot.get_local(0, 0, 0), Some(DEFAULT));
        assert_eq!(snapshot.get_local(16, 0, 0), None);
        assert_eq!(snapshot.get_index(SECTION_VOLUME), None);

        let mut seen = Vec::new();
        snapshot.for_each_non_default(|index, state| seen.push((index, state)));
        assert_eq!(seen, vec![(local_index(15, 15, 1) as u16, STONE)]);

        // The snapshot is immutable with respect to later world updates.
        world.apply(WorldEvent::BlockSet {
            position: pos,
            state: DIRT,
        });
        let newer = world.section_snapshot(chunk, section_y).unwrap();
        assert_eq!(newer.generation(), 2);
        assert_eq!(snapshot.generation(), 1);
        assert_eq!(snapshot.get_local(15, 15, 1), Some(STONE));
        assert_eq!(world.get_block(pos), BlockLookup::Known(DIRT));
    }

    #[test]
    fn dense_section_snapshot_shares_until_world_mutates() {
        let mut world = World::new();
        let chunk_pos = ChunkPos::new(0, 0);
        world.apply(WorldEvent::ChunkLoaded {
            position: chunk_pos,
            default_state: DEFAULT,
        });
        for index in 0..=SPARSE_TO_DENSE_THRESHOLD {
            let x = (index & 15) as i32;
            let z = ((index >> 4) & 15) as i32;
            let y = (index >> 8) as i32;
            world.apply(WorldEvent::BlockSet {
                position: BlockPos::new(x, y, z),
                state: STONE,
            });
        }

        let snapshot = world.section_snapshot(chunk_pos, 0).unwrap();
        let section = world
            .chunks
            .get(&chunk_pos)
            .unwrap()
            .sections
            .get(&0)
            .unwrap();
        let (SectionStorage::Dense(world_states), SectionStorage::Dense(snapshot_states)) =
            (&section.storage, &snapshot.storage)
        else {
            panic!("section should be dense after threshold promotion");
        };
        assert!(Arc::ptr_eq(world_states, snapshot_states));
        let mut enumerated = 0;
        snapshot.for_each_non_default(|_, _| enumerated += 1);
        assert_eq!(enumerated, SPARSE_TO_DENSE_THRESHOLD + 1);

        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(0, 0, 0),
            state: DIRT,
        });
        let section = world
            .chunks
            .get(&chunk_pos)
            .unwrap()
            .sections
            .get(&0)
            .unwrap();
        let SectionStorage::Dense(world_states) = &section.storage else {
            panic!("section should remain dense");
        };
        assert!(!Arc::ptr_eq(world_states, snapshot_states));
        assert_eq!(snapshot.get_local(0, 0, 0), Some(STONE));
        assert_eq!(
            world.get_block(BlockPos::new(0, 0, 0)),
            BlockLookup::Known(DIRT)
        );
    }

    #[test]
    fn loaded_chunk_snapshot_for_implicit_section_has_no_overrides() {
        let mut world = World::new();
        let chunk = ChunkPos::new(0, 0);
        world.apply(WorldEvent::ChunkLoaded {
            position: chunk,
            default_state: DEFAULT,
        });
        let snapshot = world.section_snapshot(chunk, 50).unwrap();
        assert_eq!(snapshot.non_default_count(), 0);
        assert_eq!(snapshot.get_local(15, 15, 15), Some(DEFAULT));
    }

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
    fn block_overrides_are_isolated_between_vertical_sections() {
        let mut world = World::new();
        world.apply(WorldEvent::ChunkLoaded {
            position: ChunkPos::new(0, 0),
            default_state: DEFAULT,
        });

        let lower = BlockPos::new(3, -17, 4);
        let upper = BlockPos::new(3, -1, 4);
        world.apply(WorldEvent::BlockSet {
            position: lower,
            state: DIRT,
        });
        world.apply(WorldEvent::BlockSet {
            position: upper,
            state: STONE,
        });

        assert_eq!(world.get_block(lower), BlockLookup::Known(DIRT));
        assert_eq!(world.get_block(upper), BlockLookup::Known(STONE));
        assert_eq!(
            world.get_block(BlockPos::new(3, -33, 4)),
            BlockLookup::Known(DEFAULT)
        );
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
