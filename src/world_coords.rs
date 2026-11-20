//! Coordinate conventions and reference tests for Minecraft-like worlds.
//! This module is deliberately data-only: no assets or copied game implementation.

/// Convert world-space position to the containing block coordinate (floor, not truncation).
#[inline]
pub fn block_coord(position: f64) -> i32 {
    position.floor() as i32
}

/// Convert a block coordinate to its chunk coordinate (16 blocks wide).
#[inline]
pub fn chunk_coord(block: i32) -> i32 {
    block.div_euclid(16)
}

/// Block coordinate within its chunk, always in 0..16 including negative positions.
#[inline]
pub fn local_coord(block: i32) -> u8 {
    block.rem_euclid(16) as u8
}

/// Vertical block coordinate within a 16-block section.
#[inline]
pub fn section_local_y(block_y: i32) -> u8 {
    block_y.rem_euclid(16) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_positions_use_floor_for_negative_values() {
        assert_eq!(block_coord(2.99), 2);
        assert_eq!(block_coord(0.0), 0);
        assert_eq!(block_coord(-0.01), -1);
        assert_eq!(block_coord(-2.0), -2);
    }

    #[test]
    fn chunk_mapping_handles_negative_boundaries() {
        assert_eq!(chunk_coord(0), 0);
        assert_eq!(chunk_coord(15), 0);
        assert_eq!(chunk_coord(16), 1);
        assert_eq!(chunk_coord(-1), -1);
        assert_eq!(chunk_coord(-16), -1);
        assert_eq!(chunk_coord(-17), -2);
    }

    #[test]
    fn local_mapping_is_always_zero_to_fifteen() {
        assert_eq!(local_coord(0), 0);
        assert_eq!(local_coord(15), 15);
        assert_eq!(local_coord(16), 0);
        assert_eq!(local_coord(-1), 15);
        assert_eq!(local_coord(-16), 0);
        assert_eq!(local_coord(-17), 15);
    }

    #[test]
    fn section_local_y_handles_negative_height() {
        assert_eq!(section_local_y(-1), 15);
        assert_eq!(section_local_y(-16), 0);
        assert_eq!(section_local_y(-17), 15);
        assert_eq!(section_local_y(17), 1);
    }
}
