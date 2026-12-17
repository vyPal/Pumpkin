pub mod runtime;

pub mod sky_light_height;

mod chunk_access;
mod occlusion;
mod provider;

pub use provider::{decayed, luminance_of, opacity_of, sky_descended};
pub use runtime::DynamicLightEngine;
pub use sky_light_height::{SkyLightHeight, SkyLightHeightMigration};

use pumpkin_data::{BlockDirection, BlockState};
pub struct LightEngine;
impl LightEngine {
    /// Whether a block change can move any light. Vanilla
    /// `LightEngine.hasDifferentLightProperties`.
    #[inline]
    #[must_use]
    pub fn has_different_light_properties(old_state: &BlockState, new_state: &BlockState) -> bool {
        if std::ptr::eq(old_state, new_state) || old_state.id == new_state.id {
            return false;
        }

        // Vanilla: opacity, emission, or either uses shape occlusion (stair rotate, etc.).
        old_state.opacity != new_state.opacity
            || old_state.luminance != new_state.luminance
            || occlusion::uses_shape_for_light_occlusion(old_state)
            || occlusion::uses_shape_for_light_occlusion(new_state)
    }

    /// Light lost moving from one block into another. Vanilla
    /// `LightEngine.getLightDampeningInto`, which returns 16 -- fully blocking -- when the
    /// merged face shapes occlude. Full cubes have an empty shape there, so only shaped blocks
    /// like slabs, stairs or snow can return 16; a cube is left to `simple_opacity`.
    #[inline]
    #[must_use]
    pub fn get_light_dampening_into(
        from_state: &BlockState,
        to_state: &BlockState,
        direction: BlockDirection,
        simple_opacity: u8,
    ) -> u8 {
        if occlusion::shape_occludes(from_state.id, to_state.id, direction) {
            16
        } else {
            simple_opacity
        }
    }
}
