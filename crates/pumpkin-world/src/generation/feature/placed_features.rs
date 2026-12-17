use super::configured_features::CONFIGURED_FEATURES;
use crate::{generation::proto_chunk::GenerationCache, world::WorldPortalExt};
use pumpkin_util::{math::position::BlockPos, random::RandomGenerator};

pub struct PlacedFeature {
    pub feature: Feature,
}
pub enum Feature {
    Named(pumpkin_data::configured_feature::ConfiguredFeature),
}
impl PlacedFeature {
    pub fn generate<T: GenerationCache>(
        &self,
        chunk: &mut T,
        block_registry: &dyn WorldPortalExt,
        min_y: i8,
        height: u16,
        random: &mut RandomGenerator,
        pos: BlockPos,
    ) -> bool {
        let Feature::Named(key) = self.feature;
        CONFIGURED_FEATURES.get(&key).is_some_and(|feature| {
            feature.generate(chunk, block_registry, min_y, height, random, pos)
        })
    }
}
