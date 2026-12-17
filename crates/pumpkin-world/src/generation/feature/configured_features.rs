use std::{collections::HashMap, sync::LazyLock};

use pumpkin_util::{math::position::BlockPos, random::RandomGenerator};

use super::features::{
    simple_block::SimpleBlockFeature, tree::TreeFeature, vegetation_patch,
    vegetation_patch::VegetationPatchFeature,
};
use crate::generation::proto_chunk::GenerationCache;
use crate::world::WorldPortalExt;

pub static CONFIGURED_FEATURES: LazyLock<
    HashMap<pumpkin_data::configured_feature::ConfiguredFeature, ConfiguredFeature>,
> = LazyLock::new(build_configured_features);

pub enum ConfiguredFeature {
    Tree(Box<TreeFeature>),
    SimpleBlock(SimpleBlockFeature),
    VegetationPatch(VegetationPatchFeature),
}

impl ConfiguredFeature {
    pub fn generate<T: GenerationCache>(
        &self,
        chunk: &mut T,
        block_registry: &dyn WorldPortalExt,
        min_y: i8,
        height: u16,
        random: &mut RandomGenerator,
        pos: BlockPos,
    ) -> bool {
        match self {
            Self::SimpleBlock(feature) => feature.generate(block_registry, chunk, random, pos),
            Self::Tree(feature) => feature.generate(block_registry, chunk, random, pos),
            Self::VegetationPatch(feature) => {
                feature.generate(chunk, block_registry, min_y, height, random, pos)
            }
        }
    }
}

include!("../../../../pumpkin-data/src/generated/configured_features_generated.rs");
