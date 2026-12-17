//! What the two light layers share: the per-layer storage and propagation rule, and the
//! light arithmetic both engines use.

use crate::chunk::ChunkLight;
use crate::chunk::format::LightContainer;
use crate::lighting::occlusion;
use pumpkin_data::{BlockDirection, BlockStateId};

/// Opacity of a block state, with air short-circuited before the state lookup.
#[inline]
#[must_use]
pub fn opacity_of(state_id: BlockStateId) -> u8 {
    if state_id == BlockStateId::AIR {
        0
    } else {
        state_id.to_state().opacity
    }
}

/// Emitted block light of a block state, with air short-circuited before the state lookup.
#[inline]
#[must_use]
pub fn luminance_of(state_id: BlockStateId) -> u8 {
    if state_id == BlockStateId::AIR {
        0
    } else {
        state_id.to_state().luminance
    }
}

/// Light level after one propagation step through a block of `opacity`.
///
/// Vanilla `LayerLightEngine`: `level - max(1, opacity)`.
#[inline]
#[must_use]
pub const fn decayed(level: u8, opacity: u8) -> u8 {
    level.saturating_sub(if opacity > 1 { opacity } else { 1 })
}

/// Sky light one block further down: 15 passes through transparent blocks undimmed,
/// anything below that decays like a normal step.
#[inline]
#[must_use]
pub const fn sky_descended(level: u8, opacity: u8) -> u8 {
    if level == 15 && opacity == 0 {
        15
    } else {
        decayed(level, opacity)
    }
}

pub trait LightProvider {
    const MISSING: u8;
    fn level_sections_mut(light: &mut ChunkLight) -> &mut [LightContainer];
    fn propagate_level(current_level: u8, opacity: u8, dir: BlockDirection) -> u8;
    /// Vanilla `maxPossibleNewToLevel`: opacity 0, skip the block read.
    fn max_possible(current_level: u8, dir: BlockDirection) -> u8;
    /// Vanilla `propagateIncrease` for one neighbour: the level `incoming` light raises a cell
    /// holding `stored` to, or `None` when the cell keeps its light. `state` is only read
    /// when the light could rise at all.
    #[inline]
    fn raised_level(
        stored: u8,
        incoming: u8,
        from: BlockStateId,
        dir: BlockDirection,
        state: impl FnOnce() -> BlockStateId,
    ) -> Option<u8> {
        if stored >= Self::max_possible(incoming, dir) {
            return None;
        }
        let state_id = state();
        if occlusion::shape_occludes(from, state_id, dir) {
            return None;
        }
        let new_level = Self::propagate_level(incoming, opacity_of(state_id), dir);
        (new_level > stored).then_some(new_level)
    }
}

pub struct BlockLightProvider;
impl LightProvider for BlockLightProvider {
    const MISSING: u8 = 0;
    #[inline]
    fn level_sections_mut(light: &mut ChunkLight) -> &mut [LightContainer] {
        &mut light.block_light
    }
    #[inline]
    fn propagate_level(current_level: u8, opacity: u8, _dir: BlockDirection) -> u8 {
        decayed(current_level, opacity)
    }
    #[inline]
    fn max_possible(current_level: u8, _dir: BlockDirection) -> u8 {
        current_level.saturating_sub(1)
    }
}

pub struct SkyLightProvider;
impl LightProvider for SkyLightProvider {
    const MISSING: u8 = 15;
    #[inline]
    fn level_sections_mut(light: &mut ChunkLight) -> &mut [LightContainer] {
        &mut light.sky_light
    }
    #[inline]
    fn propagate_level(current_level: u8, opacity: u8, dir: BlockDirection) -> u8 {
        if dir == BlockDirection::Down {
            sky_descended(current_level, opacity)
        } else {
            decayed(current_level, opacity)
        }
    }
    #[inline]
    fn max_possible(current_level: u8, dir: BlockDirection) -> u8 {
        // Straight down, a full 15 passes through transparent blocks undimmed.
        if dir == BlockDirection::Down {
            current_level
        } else {
            current_level.saturating_sub(1)
        }
    }
}
