use horizon_core::paletted::{PalettedContainer, Strategy};
use horizon_world::registry::BlockStateId;
use std::sync::atomic::{AtomicI16, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

/// The vanilla Overworld's column, which every dimension's chunks hold for
/// now (`LevelShape::column`).
pub const MIN_Y: i32 = -64;
pub const HEIGHT: i32 = 384;
pub const SECTIONS: usize = (HEIGHT / 16) as usize;

/// The span of block Y a chunk holds: from `min_y`, `sections` sections up
/// (`LevelShape::column`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnLayout {
    min_y: i32,
    sections: usize,
}
impl ColumnLayout {
    pub const VANILLA: Self = Self {
        min_y: MIN_Y,
        sections: SECTIONS,
    };
    /// The column of a level from `min_y`, `height` high
    /// (`LevelShape::column`).
    pub fn of_level(min_y: i32, height: i32) -> Self {
        let low = min_y.min(MIN_Y);
        let high = (min_y + height).max(MIN_Y + HEIGHT);
        Self {
            min_y: low,
            sections: ((high - low) / 16) as usize,
        }
    }
    /// `DimensionType.MIN_Y`, `MAX_Y`: 12 bits of `BlockPos` Y, less 32.
    pub const LOWEST_Y: i32 = -2032;
    pub const HIGHEST_Y: i32 = 2031;
    /// A dimension type's `min_y` and `height`, as its codec accepts them:
    /// multiples of 16, at least 16 high, within `LOWEST_Y..=HIGHEST_Y`.
    pub fn new(min_y: i32, height: i32) -> Result<Self, String> {
        if min_y % 16 != 0 || height % 16 != 0 {
            return Err(format!(
                "min_y {min_y} and height {height} must be multiples of 16"
            ));
        }
        if height < 16 {
            return Err(format!("height {height} is below 16"));
        }
        if min_y < Self::LOWEST_Y
            || i64::from(min_y) + i64::from(height) > i64::from(Self::HIGHEST_Y) + 1
        {
            return Err(format!(
                "min_y {min_y} with height {height} leaves {}..={}",
                Self::LOWEST_Y,
                Self::HIGHEST_Y
            ));
        }
        Ok(Self {
            min_y,
            sections: (height / 16) as usize,
        })
    }
    pub fn min_y(self) -> i32 {
        self.min_y
    }
    /// One above the highest block.
    pub fn max_y(self) -> i32 {
        self.min_y + self.height()
    }
    pub fn height(self) -> i32 {
        self.sections as i32 * 16
    }
    pub fn sections(self) -> usize {
        self.sections
    }
    /// The index of the section holding block `y`, if the column holds it.
    pub fn section_index(self, y: i32) -> Option<usize> {
        usize::try_from((i64::from(y) - i64::from(self.min_y)) >> 4)
            .ok()
            .filter(|&s| s < self.sections)
    }
    /// The minimum block Y of section `index`.
    pub fn section_y(self, index: usize) -> i32 {
        self.min_y + index as i32 * 16
    }
}
/// `true` for each section of `layout`: what callers that keep no
/// per-section record (of fluids, say) pass as "every section may have it".
impl Default for ColumnLayout {
    fn default() -> Self {
        Self::VANILLA
    }
}

pub const BIOME_STRATEGY: Strategy = Strategy::biomes(16);

/// Bits of the block states' global palette: 16 for vanilla's 35,723 states
/// (what vanilla servers and clients send), more when content mods add states
/// past 65,536 (docs/modpacks.md). Set once, before the first chunk.
static BLOCK_BITS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(16);
/// States in the registry, set with [`BLOCK_BITS`].
static BLOCK_STATES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

/// Block states are `PalettedContainer`s over the registry: vanilla's 16-bit
/// global palette, wider with enough content mods.
pub fn block_strategy() -> Strategy {
    Strategy::blocks(BLOCK_BITS.load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether the registry has this state. Every id is known until the registry is loaded.
pub fn known_block_state(id: u32) -> bool {
    id < BLOCK_STATES.load(std::sync::atomic::Ordering::Relaxed)
}

/// A server's block container in our palette width. Ids past our registry (a
/// server or host with mods we lack) read as air: every per-state table is
/// indexed by them, and a palette's unused entries are scanned too.

/// Sizes the block states' global palette for a registry of `states`.
pub fn set_block_states(states: usize) {
    let bits = horizon_core::paletted::ceil_log2(states).max(16);
    BLOCK_BITS.store(bits, std::sync::atomic::Ordering::Relaxed);
    BLOCK_STATES.store(
        u32::try_from(states).unwrap_or(u32::MAX),
        std::sync::atomic::Ordering::Relaxed,
    );
    forget_shared();
}

/// One allocation per kind of uniform section (a single block, a single
/// biome and one light value), shared by every column that has it, keyed by
/// (block, biome, light). A tall column is mostly such sections: air with
/// full sky light above the terrain. Edits copy them (`Arc::make_mut`).
type SharedSections = std::collections::HashMap<(u32, u32, u8), Arc<Section>>;
static SHARED: std::sync::Mutex<Option<SharedSections>> = std::sync::Mutex::new(None);

/// Replaces the uniform sections of `sections` with the shared ones.
pub fn share_uniform(sections: &mut [Arc<Section>]) {
    let key = |s: &Section| -> Option<(u32, u32, u8)> {
        let Light::Uniform(light) = s.light else {
            return None;
        };
        if s.blocks.bits() != 0 || s.biomes.bits() != 0 {
            return None;
        }
        Some((s.blocks.uniform()?, s.biomes.uniform()?, light))
    };
    let Ok(mut shared) = SHARED.lock() else {
        return;
    };
    let shared = shared.get_or_insert_with(Default::default);
    for section in sections {
        let Some(k) = key(section) else {
            continue;
        };
        let one = shared.entry(k).or_insert_with(|| section.clone());
        if !Arc::ptr_eq(one, section) {
            *section = one.clone();
        }
    }
}

/// Forgets the shared sections, when the palette changes.
fn forget_shared() {
    if let Ok(mut shared) = SHARED.lock() {
        *shared = None;
    }
}
/// Packed light per block: sky light in the high nibble, block light in the
/// low one. A section keeps only the kind of light that varies in it
/// (`Light::packed`): most sections have no block light and only sky light
/// that changes, or the reverse below ground.
#[derive(Clone)]
pub enum Light {
    Uniform(u8),
    /// Sky light per block, as nibbles (block `i` in byte `i / 2`, the even
    /// one in the low nibble, as a vanilla DataLayer), and one block light.
    Sky(Box<[u8; 2048]>, u8),
    /// Block light per block, as nibbles, and one sky light.
    Block(Box<[u8; 2048]>, u8),
    Full(Box<[u8; 4096]>),
}
#[inline]
fn nibble(layer: &[u8; 2048], i: usize) -> u8 {
    layer[i >> 1] >> ((i & 1) << 2) & 15
}
impl Light {
    #[inline]
    pub fn get(&self, i: usize) -> u8 {
        match self {
            Self::Uniform(v) => *v,
            Self::Sky(layer, block) => nibble(layer, i) << 4 | block,
            Self::Block(layer, sky) => sky << 4 | nibble(layer, i),
            Self::Full(a) => a[i],
        }
    }
    /// The smallest form of packed light per block.
    pub fn packed(light: Box<[u8; 4096]>) -> Self {
        match Self::classify(&light) {
            (false, false, first) => Self::Uniform(first),
            (true, false, first) => Self::Sky(Self::pack_layer(&light, 4), first & 15),
            (false, true, first) => Self::Block(Self::pack_layer(&light, 0), first >> 4),
            (true, true, _) => Self::Full(light),
        }
    }
    /// The smallest form of packed light per block, allocating a 4 KiB box only
    /// when both sky and block light vary within the section.
    pub fn from_slice(light: &[u8; 4096]) -> Self {
        match Self::classify(light) {
            (false, false, first) => Self::Uniform(first),
            (true, false, first) => Self::Sky(Self::pack_layer(light, 4), first & 15),
            (false, true, first) => Self::Block(Self::pack_layer(light, 0), first >> 4),
            (true, true, _) => Self::Full(Box::new(*light)),
        }
    }
    fn classify(light: &[u8; 4096]) -> (bool, bool, u8) {
        let first = light[0];
        let (mut sky_varies, mut block_varies) = (false, false);
        for &v in light.iter() {
            let d = v ^ first;
            sky_varies |= d & 0xF0 != 0;
            block_varies |= d & 15 != 0;
        }
        (sky_varies, block_varies, first)
    }
    fn pack_layer(light: &[u8; 4096], shift: u32) -> Box<[u8; 2048]> {
        let mut layer = Box::new([0u8; 2048]);
        for (out, pair) in layer.iter_mut().zip(light.as_chunks::<2>().0) {
            *out = (pair[0] >> shift & 15) | (pair[1] >> shift & 15) << 4;
        }
        layer
    }
    /// The packed light of blocks `at..at + out.len()`, into `out`.
    #[inline]
    pub fn copy_run(&self, at: usize, out: &mut [u8]) {
        match self {
            Self::Uniform(v) => out.fill(*v),
            Self::Full(a) => out.copy_from_slice(&a[at..at + out.len()]),
            Self::Sky(layer, block) => {
                for (k, o) in out.iter_mut().enumerate() {
                    *o = nibble(layer, at + k) << 4 | block;
                }
            }
            Self::Block(layer, sky) => {
                for (k, o) in out.iter_mut().enumerate() {
                    *o = sky << 4 | nibble(layer, at + k);
                }
            }
        }
    }
    /// The packed light of every block, in index order.
    pub fn to_array(&self) -> Box<[u8; 4096]> {
        match self {
            Self::Full(a) => a.clone(),
            Self::Uniform(v) => Box::new([*v; 4096]),
            _ => Box::new(std::array::from_fn(|i| self.get(i))),
        }
    }
    /// Whether any block's packed light has a bit of `mask` set.
    pub fn any(&self, mask: u8) -> bool {
        let layer_any = |layer: &[u8; 2048]| layer.iter().any(|&v| v != 0);
        match self {
            Self::Uniform(v) => v & mask != 0,
            Self::Sky(layer, block) => block & mask != 0 || (mask & 0xF0 != 0 && layer_any(layer)),
            Self::Block(layer, sky) => {
                (sky << 4) & mask != 0 || (mask & 15 != 0 && layer_any(layer))
            }
            Self::Full(a) => a.iter().any(|v| v & mask != 0),
        }
    }
    /// Whether any block's packed light differs from `v` in the bits of `mask`.
    pub fn any_not(&self, mask: u8, v: u8) -> bool {
        match self {
            Self::Uniform(u) => (u ^ v) & mask != 0,
            Self::Full(a) => a.iter().any(|u| (u ^ v) & mask != 0),
            _ => (0..4096).any(|i| (self.get(i) ^ v) & mask != 0),
        }
    }
    /// Heap bytes it holds.
    pub fn heap_bytes(&self) -> usize {
        match self {
            Self::Uniform(_) => 0,
            Self::Sky(..) | Self::Block(..) => 2048,
            Self::Full(_) => 4096,
        }
    }
    /// Whether every block's light is the same as in `other`.
    pub fn same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Uniform(a), Self::Uniform(b)) => a == b,
            (Self::Full(a), Self::Full(b)) => a == b,
            (Self::Sky(a, x), Self::Sky(b, y)) | (Self::Block(a, x), Self::Block(b, y)) => {
                x == y && a == b
            }
            _ => (0..4096).all(|i| self.get(i) == other.get(i)),
        }
    }
}
/// One of a chunk's heightmaps (`Chunk::surface`): the heights, built whole on the first read,
/// and the columns a write may have moved since, each found again on its next read. Reads share
/// the chunk (helper threads read the world): a stale column is found the same by any of them.
#[derive(Default)]
struct Heights {
    heights: OnceLock<Box<[AtomicI16; 256]>>,
    stale: [AtomicU64; 4],
}
impl Heights {
    /// `Heightmap.update`: a write two or more below column `i`'s height can't move it; any
    /// other marks the column.
    fn write(&mut self, i: usize, y: i32) {
        let Some(heights) = self.heights.get_mut() else {
            return;
        };
        let stale = self.stale[i >> 6].get_mut();
        if *stale & 1 << (i & 63) == 0 && y >= i32::from(*heights[i].get_mut()) - 1 {
            *stale |= 1 << (i & 63);
        }
    }
}
impl Clone for Heights {
    fn clone(&self) -> Self {
        let copy = Self::default();
        // A reader can refresh a height and then clear its stale bit while we clone. Copy the
        // bits first: a stale snapshot will rescan; a clean one acquires the refreshed height.
        // Copying heights first could keep an old height with a newly cleared bit.
        for (to, from) in copy.stale.iter().zip(&self.stale) {
            to.store(from.load(Ordering::Acquire), Ordering::Relaxed);
        }
        if let Some(heights) = self.heights.get() {
            let _ = copy.heights.set(Box::new(std::array::from_fn(|i| {
                AtomicI16::new(heights[i].load(Ordering::Relaxed))
            })));
        }
        copy
    }
}
#[inline]
fn column(x: i32, z: i32) -> usize {
    ((z & 15) << 4 | (x & 15)) as usize
}
#[inline]
pub fn index(x: i32, y: i32, z: i32) -> usize {
    ((y & 15) << 8 | (z & 15) << 4 | (x & 15)) as usize
}
#[derive(Clone)]
pub struct Section {
    pub blocks: PalettedContainer,
    /// Biome table index per 4x4x4 cell, `(y << 2 | z) << 2 | x`.
    pub biomes: PalettedContainer,
    pub light: Light,
}
impl Default for Section {
    fn default() -> Self {
        Self {
            blocks: PalettedContainer::new(block_strategy(), 0),
            biomes: PalettedContainer::new(BIOME_STRATEGY, 0),
            light: Light::Uniform(0xF0),
        }
    }
}
impl Section {
    #[inline]
    pub fn get(&self, i: usize) -> u32 {
        self.blocks.get(i)
    }
    pub fn set(&mut self, i: usize, v: u32) -> u32 {
        self.blocks.set(i, v)
    }
    /// All 4,096 block states in index order.
    pub fn unpack(&self, out: &mut [u32; 4096]) {
        self.blocks.unpack(out);
    }
    /// The block states of a whole section at once.
    pub fn from_blocks(values: &[u32; 4096]) -> PalettedContainer {
        PalettedContainer::from_values(block_strategy(), values)
    }
    #[inline]
    pub fn light(&self, i: usize) -> u8 {
        self.light.get(i)
    }
    pub fn is_uniform(&self, v: u32) -> bool {
        self.blocks.is_uniform(v)
    }
    /// Whether every block, biome and light value is the same as `other`'s.
    pub fn same_as(&self, other: &Self) -> bool {
        self.blocks == other.blocks
            && self.biomes == other.biomes
            && self.light.same_as(&other.light)
    }
    /// Heap bytes held by the block, biome and light storage (benchmark accounting).
    pub fn heap_bytes(&self) -> usize {
        self.blocks.heap_bytes() + self.biomes.heap_bytes() + self.light.heap_bytes()
    }
    /// Collapse storage that became uniform, and drop palette entries no
    /// block uses any more.
    pub fn compact(&mut self) {
        for container in [&mut self.blocks, &mut self.biomes] {
            if container.bits() != 0
                && let Some(v) = container.uniform()
            {
                *container = PalettedContainer::new(container.strategy(), v);
            }
        }
        // Only the kind of light that varies is kept.
        if matches!(self.light, Light::Full(_)) {
            let Light::Full(a) = std::mem::replace(&mut self.light, Light::Uniform(0)) else {
                unreachable!()
            };
            self.light = Light::packed(a);
        }
    }
}
/// The heap bytes of a set of columns by what holds them (`Chunk::census`,
#[derive(Clone)]
pub struct Chunk {
    pub x: i32,
    pub z: i32,
    /// The minimum block Y of `sections[0]` (the layout's when it was made).
    min_y: i32,
    pub sections: Vec<Arc<Section>>,
    /// `Heightmap.Types.WORLD_SURFACE` per column (`z << 4 | x`): one above
    /// the highest non-air block, or the column's minimum Y. Built on the first read; a
    /// `set` that can move a column's surface marks that column, found again on its next read.
    surface: Heights,
    /// `Heightmap.Types.MOTION_BLOCKING` per column, kept like `surface`.
    motion_blocking: Heights,
    pub lit: bool,
    /// Light read from a save with `isLightOn`: no light job is needed.
    pub light_loaded: bool,
    /// Newly generated (not loaded from a save): eligible for generation-time spawns.
    pub fresh: bool,
    /// Finished from a proto chunk just now, in any kind of world, not read
    /// from a save (`ChunkEvent.Load`'s `isNewChunk`).
    pub generated: bool,
    /// Block entities read from a save, moved into the world on arrival.
    pub block_entities: Vec<((i32, i32, i32), block_entity::BlockEntity)>,
    /// `CustomName` of the container block entities (shown as the screen title).
    pub block_names: Vec<((i32, i32, i32), Tag)>,
    /// Generation postprocessing marks (ProtoChunk.postProcessing) as world
    /// positions, applied once by LevelChunk.postProcessGeneration.
    pub postprocess: Vec<[i32; 3]>,
    /// Saved data Horizon keeps but does not simulate (save.rs).
    pub saved: Option<Arc<ChunkExtras>>,
    /// Validated container limits, rebuilt on chunk admission and extras writes.
    pub container_stack_limits: std::collections::HashMap<(i32, i32, i32), u32>,
    /// Entities read from a save (vanilla entity NBT), spawned on arrival.
    pub entities: Vec<horizon_core::nbt::Tag>,
    /// Structure starts reaching into this chunk (`structures.References`):
    /// structure id and the start's chunk.
    pub structure_refs: Vec<(Arc<str>, (i32, i32))>,
    /// The starts generation made in this chunk (`structures.starts`), saved
    /// with the state their placement has reached by then.
    pub structure_starts: Vec<Arc<horizon_world::worldgen::structure::start::StructureStart>>,
    /// What the cells of `dynamic_light` blocks emit where a part answered `light_emission`
    /// (`IBlockExtension.getLightEmission`), by [`Self::dynamic_cell`]: the light engine seeds them
    /// from here, and a cell without an entry emits its state's own light. Asked on the thread that
    /// owns the level, dropped with the chunk, never saved.
    pub dynamic_emission: crate::fast_hash::FxHashMap<u32, u8>,
    /// The chunk came in holding a `dynamic_light` state and its cells are not asked yet: no light
    /// job reads it until they are (`streaming::light_region_ready`).
    pub dynamic_pending: bool,
}
