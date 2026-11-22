// Ported from horizon crates/horizon-client-render/src/chunk.rs at commit 4e25c24d (LGPL-3.0-or-later).
//! Resident chunk storage: sections, light and the column layout (trimmed to what the light engine reads).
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
impl Default for ColumnLayout {
    fn default() -> Self {
        Self::VANILLA
    }
}

/// Biomes are 4x4x4 containers with 16-bit IDs, including saved placeholders.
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
    /// What the cells of `dynamic_light` blocks emit where a part answered `light_emission`
    /// (`IBlockExtension.getLightEmission`), by [`Self::dynamic_cell`]: the light engine seeds them
    /// from here, and a cell without an entry emits its state's own light. Asked on the thread that
    /// owns the level, dropped with the chunk, never saved.
    pub dynamic_emission: crate::fast_hash::FxHashMap<u32, u8>,
    /// The chunk came in holding a `dynamic_light` state and its cells are not asked yet: no light
    /// job reads it until they are (`streaming::light_region_ready`).
    pub dynamic_pending: bool,
}
impl Chunk {
    /// An all-air chunk in the current `layout`.
    pub fn empty(x: i32, z: i32) -> Self {
        Self::with_layout(x, z, ColumnLayout::VANILLA)
    }
    pub fn with_layout(x: i32, z: i32, layout: ColumnLayout) -> Self {
        let mut one = [Arc::new(Section::default())];
        share_uniform(&mut one);
        let [empty] = one;
        Self {
            x,
            z,
            min_y: layout.min_y(),
            sections: (0..layout.sections()).map(|_| empty.clone()).collect(),
            surface: Heights::default(),
            motion_blocking: Heights::default(),
            lit: false,
            light_loaded: false,
            fresh: false,
            generated: false,
            dynamic_emission: Default::default(),
            dynamic_pending: false,
        }
    }
    /// The [`Self::dynamic_emission`] key of the cell at `y` (chunk-local `x`, `z`):
    /// `section << 12 | y << 8 | z << 4 | x`; `None` outside the column.
    pub fn dynamic_cell(&self, x: i32, y: i32, z: i32) -> Option<u32> {
        Some((self.section_index(y)? as u32) << 12 | index(x, y, z) as u32)
    }
    /// The minimum block Y of the column.
    #[inline]
    pub fn min_y(&self) -> i32 {
        self.min_y
    }
    /// The column the chunk holds.
    pub fn layout(&self) -> ColumnLayout {
        ColumnLayout {
            min_y: self.min_y,
            sections: self.sections.len(),
        }
    }
    /// One above the column's highest block.
    #[inline]
    pub fn max_y(&self) -> i32 {
        self.min_y + self.sections.len() as i32 * 16
    }
    /// The index of the section holding block `y`, if the column holds it.
    #[inline]
    pub fn section_index(&self, y: i32) -> Option<usize> {
        usize::try_from((i64::from(y) - i64::from(self.min_y)) >> 4)
            .ok()
            .filter(|&s| s < self.sections.len())
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32, z: i32) -> u32 {
        match self.section_index(y) {
            Some(s) => self.sections[s].get(index(x, y, z)),
            None => 0,
        }
    }
    #[inline]
    pub fn block(&self, x: i32, y: i32, z: i32) -> BlockStateId {
        BlockStateId(self.get(x, y, z))
    }
    /// The highest y where `matches`, scanning down. Sections holding only
    /// `skip` are passed over whole: `matches` must be false for it.
    pub fn highest(&self, skip: u32, mut matches: impl FnMut(i32) -> bool) -> Option<i32> {
        self.sections
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, section)| !section.is_uniform(skip))
            .find_map(|(s, _)| {
                let base = self.min_y + s as i32 * 16;
                (base..base + 16).rev().find(|&y| matches(y))
            })
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, v: u32) -> u32 {
        let Some(s) = self.section_index(y) else {
            return v;
        };
        let previous = Arc::make_mut(&mut self.sections[s]).set(index(x, y, z), v);
        // `Heightmap.update`: a write two or more below a map's height can't
        // move it. Any other change rebuilds that map on the next read.
        if previous != v {
            // A part's answer was for the state the cell held.
            if !self.dynamic_emission.is_empty() {
                self.dynamic_emission
                    .remove(&((s as u32) << 12 | index(x, y, z) as u32));
            }
            for map in [&mut self.surface, &mut self.motion_blocking] {
                map.write(column(x, z), y);
            }
        }
        previous
    }
    /// Section `s`'s block states replaced whole (a bulk edit): its storage
    /// compacted, and the heightmaps built again on their next read.
    pub fn replace_blocks(&mut self, s: usize, values: &[u32; 4096]) {
        // The parts' answers of the cells whose state changes go with it.
        let old = &self.sections[s];
        self.dynamic_emission.retain(|&cell, _| {
            let i = (cell & 4095) as usize;
            cell >> 12 != s as u32 || old.get(i) == values[i]
        });
        let section = Arc::make_mut(&mut self.sections[s]);
        section.blocks = Section::from_blocks(values);
        section.compact();
        self.surface = Heights::default();
        self.motion_blocking = Heights::default();
    }
    /// `getHeight(Heightmap.Types.WORLD_SURFACE, x, z)` (`x`, `z` within the
    /// chunk): one above the highest block that isn't `air`, or the column's
    /// minimum Y.
    /// Sections must change only through `set` once this has been read.
    pub fn world_surface(&self, x: i32, z: i32, air: impl Fn(u32) -> bool) -> i32 {
        self.height(&self.surface, x, z, |v| !air(v))
    }
    /// `getHeight(Heightmap.Types.MOTION_BLOCKING, x, z)` (`x`, `z` within
    /// the chunk): one above the highest state where `blocks` (a motion
    /// blocking block or a fluid), or the column's minimum Y. Kept as
    /// `world_surface` is.
    pub fn motion_blocking(&self, x: i32, z: i32, blocks: impl Fn(u32) -> bool) -> i32 {
        self.height(&self.motion_blocking, x, z, blocks)
    }
    /// One column's height in `map`: the whole map built on its first read, a column a write
    /// marked found again down that column alone.
    fn height(&self, map: &Heights, x: i32, z: i32, counts: impl Fn(u32) -> bool) -> i32 {
        let heights = map.heights.get_or_init(|| {
            let built = self.prime(&counts);
            Box::new(std::array::from_fn(|i| AtomicI16::new(built[i])))
        });
        let i = column(x, z);
        let (word, bit) = (i >> 6, 1u64 << (i & 63));
        if map.stale[word].load(Ordering::Acquire) & bit != 0 {
            let height = self.column_height(i, &counts);
            heights[i].store(height, Ordering::Relaxed);
            map.stale[word].fetch_and(!bit, Ordering::Release);
            return i32::from(height);
        }
        i32::from(heights[i].load(Ordering::Relaxed))
    }
    /// [`Self::prime`] for column `i` alone.
    fn column_height(&self, i: usize, counts: impl Fn(u32) -> bool) -> i16 {
        for (s, section) in self.sections.iter().enumerate().rev() {
            if section.blocks.uniform().is_some_and(|v| !counts(v)) {
                continue;
            }
            let base = self.min_y + s as i32 * 16;
            if let Some(dy) = (0..16)
                .rev()
                .find(|&dy| counts(section.blocks.get(dy << 8 | i)))
            {
                return (base + dy as i32 + 1) as i16;
            }
        }
        self.min_y as i16
    }
    /// `Heightmap.primeHeightmaps`: each section from the top, skipping
    /// those of one state that doesn't count, until every column is found.
    fn prime(&self, counts: impl Fn(u32) -> bool) -> Box<[i16; 256]> {
        let mut surface = Box::new([self.min_y as i16; 256]);
        let mut found = [false; 256];
        let mut left = 256;
        let mut values = [0u32; 4096];
        for (s, section) in self.sections.iter().enumerate().rev() {
            if left == 0 {
                break;
            }
            if section.blocks.uniform().is_some_and(|v| !counts(v)) {
                continue;
            }
            section.unpack(&mut values);
            let base = self.min_y + s as i32 * 16;
            for i in 0..256 {
                if found[i] {
                    continue;
                }
                if let Some(dy) = (0..16).rev().find(|&dy| counts(values[dy << 8 | i])) {
                    surface[i] = (base + dy as i32 + 1) as i16;
                    found[i] = true;
                    left -= 1;
                }
            }
        }
        surface
    }
    #[inline]
    pub fn light(&self, x: i32, y: i32, z: i32) -> u8 {
        match self.section_at(y) {
            Ok(section) => section.light(index(x, y, z)),
            Err(light) => light,
        }
    }
    /// The section holding block height `y`, or the light of the air outside the
    /// column's sections there: none below them, full sky above.
    #[inline]
    pub fn section_at(&self, y: i32) -> Result<&Section, u8> {
        match self.section_index(y) {
            Some(s) => Ok(&self.sections[s]),
            None if y < self.min_y => Err(0),
            None => Err(0xF0),
        }
    }
    /// Heap bytes held by the sections (benchmark accounting).
    pub fn heap_bytes(&self) -> usize {
        self.sections.iter().map(|s| s.heap_bytes()).sum::<usize>()
    }
    /// Biome table index at a block position (`ChunkAccess.getNoiseBiome` with
    /// the quart y clamped to the column).
    #[inline]
    pub fn biome(&self, x: i32, y: i32, z: i32) -> u16 {
        let qy = ((y - self.min_y) >> 2).clamp(0, self.sections.len() as i32 * 4 - 1);
        self.sections[(qy >> 2) as usize]
            .biomes
            .get(((qy & 3) << 4 | ((z & 15) >> 2) << 2 | (x & 15) >> 2) as usize) as u16
    }
    /// Sets the biome of one quart cell (`qy` counts from the column's bottom).
    pub fn set_biome_cell(&mut self, qx: i32, qy: i32, qz: i32, biome: u16) {
        let section = Arc::make_mut(&mut self.sections[(qy >> 2) as usize]);
        section.biomes.set(
            ((qy & 3) << 4 | (qz & 3) << 2 | (qx & 3)) as usize,
            u32::from(biome),
        );
    }
}
