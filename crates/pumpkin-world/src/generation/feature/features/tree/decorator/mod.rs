use std::borrow::Cow;

use crate::{generation::proto_chunk::GenerationCache, world::WorldPortalExt};
use alter_ground::AlterGroundTreeDecorator;
use attached_to_leaves::AttachedToLeavesTreeDecorator;
use beehive::BeehiveTreeDecorator;
use leave_vine::LeavesVineTreeDecorator;
use pumpkin_util::{math::position::BlockPos, random::RandomGenerator};

use trunk_vine::TrunkVineTreeDecorator;

pub mod alter_ground;
pub mod attached_to_leaves;
pub mod beehive;
pub mod leave_vine;
pub mod trunk_vine;

pub enum TreeDecorator {
    TrunkVine(TrunkVineTreeDecorator),
    LeaveVine(LeavesVineTreeDecorator),
    Beehive(BeehiveTreeDecorator),
    AlterGround(AlterGroundTreeDecorator),
    AttachedToLeaves(AttachedToLeavesTreeDecorator),
}

impl TreeDecorator {
    #[expect(clippy::too_many_arguments)]
    pub fn generate<T: GenerationCache>(
        &self,
        chunk: &mut T,
        block_registry: &dyn WorldPortalExt,
        random: &mut RandomGenerator,
        root_positions: &[BlockPos],
        log_positions: &[BlockPos],
        foliage_positions: &[BlockPos],
        decorations: &mut Vec<BlockPos>,
    ) {
        match self {
            Self::TrunkVine(_decorator) => {
                TrunkVineTreeDecorator::generate(chunk, random, log_positions, decorations);
            }
            Self::LeaveVine(decorator) => {
                decorator.generate(chunk, random, foliage_positions, decorations);
            }
            Self::Beehive(decorator) => {
                decorator.generate(chunk, random, log_positions, foliage_positions, decorations);
            }
            Self::AlterGround(decorator) => {
                decorator.generate(
                    chunk,
                    block_registry,
                    random,
                    root_positions,
                    log_positions,
                    decorations,
                );
            }
            Self::AttachedToLeaves(decorator) => {
                decorator.generate(
                    chunk,
                    block_registry,
                    random,
                    foliage_positions,
                    decorations,
                );
            }
        }
    }

    pub(super) fn get_leaf_litter_positions<'a>(
        root_positions: &'a [BlockPos],
        log_positions: &'a [BlockPos],
    ) -> Cow<'a, [BlockPos]> {
        if root_positions.is_empty() {
            return Cow::Borrowed(log_positions);
        }

        if log_positions
            .first()
            .is_some_and(|log| root_positions[0].0.y == log.0.y)
        {
            let mut list = Vec::with_capacity(root_positions.len() + log_positions.len());
            list.extend_from_slice(log_positions);
            list.extend_from_slice(root_positions);
            return Cow::Owned(list);
        }

        Cow::Borrowed(root_positions)
    }
}
