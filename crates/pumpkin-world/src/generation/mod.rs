//! Gameplay growth and runtime template helpers used on existing terrain.
pub mod block_predicate;
pub mod block_state_provider;
pub mod feature;
pub mod height_limit;

pub mod noise;
pub mod proto_chunk;
pub mod structure;
pub mod section_coords {
    #[inline]
    #[must_use]
    pub const fn block_to_section(coord: i32) -> i32 {
        coord >> 4
    }

    #[must_use]
    pub const fn get_offset_pos(chunk_coord: i32, offset: i32) -> i32 {
        section_to_block(chunk_coord) + offset
    }

    #[inline]
    #[must_use]
    pub const fn section_to_block(coord: i32) -> i32 {
        coord << 4
    }
}
