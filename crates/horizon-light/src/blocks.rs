// Ported from horizon crates/horizon-items/src/blocks.rs at commit 4e25c24d (LGPL-3.0-or-later).
//! The per-state block facts the light engine reads (the rest of `BlockFacts` is not ported).
use horizon_world::registry::BlockStateId;

pub struct StateFacts {
    pub emission: u8,
    /// The block declares `dynamic_light`: its parts' `light_emission` answers what a cell emits
    /// (`IBlockExtension.hasDynamicLightEmission`); `emission` is the light of a cell without one.
    pub dynamic_light: bool,
    pub dampening: u8,
    pub shape_occlusion: bool,
    pub can_occlude: bool,
}

pub struct BlockFacts {
    pub states: Vec<StateFacts>,
    pub air: BlockStateId,
}
