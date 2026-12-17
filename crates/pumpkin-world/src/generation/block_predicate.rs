use crate::{generation::proto_chunk::GenerationCache, world::WorldPortalExt};
use pumpkin_data::{BlockStateId, tag};
use pumpkin_util::math::{position::BlockPos, vector3::Vector3};

pub enum BlockPredicate {
    MatchingBlockTag(MatchingBlockTagPredicate),
    Not(NotBlockPredicate),
}
impl BlockPredicate {
    pub fn test<T: GenerationCache>(
        &self,
        block_registry: &dyn WorldPortalExt,
        chunk: &T,
        pos: &BlockPos,
    ) -> bool {
        match self {
            Self::MatchingBlockTag(predicate) => predicate.test(chunk, pos),
            Self::Not(predicate) => predicate.test(block_registry, chunk, pos),
        }
    }
}
pub struct MatchingBlockTagPredicate {
    pub offset: OffsetBlocksBlockPredicate,
    pub tag: tag::Tag,
}

impl MatchingBlockTagPredicate {
    pub fn test<T: GenerationCache>(&self, chunk: &T, pos: &BlockPos) -> bool {
        let state = self.offset.get_id(chunk, pos);
        state.to_block_id().has_tag(self.tag)
    }
}
pub struct NotBlockPredicate {
    pub predicate: Box<BlockPredicate>,
}

impl NotBlockPredicate {
    pub fn test<T: GenerationCache>(
        &self,
        block_registry: &dyn WorldPortalExt,
        chunk: &T,
        pos: &BlockPos,
    ) -> bool {
        !self.predicate.test(block_registry, chunk, pos)
    }
}
pub struct OffsetBlocksBlockPredicate {
    pub offset: Option<Vector3<i32>>,
}

impl OffsetBlocksBlockPredicate {
    #[must_use]
    pub fn get(&self, pos: &BlockPos) -> BlockPos {
        if let Some(offset) = self.offset {
            return pos.offset(offset);
        }
        *pos
    }
    pub fn get_id<T: GenerationCache>(&self, chunk: &T, pos: &BlockPos) -> BlockStateId {
        let pos = self.get(pos);
        GenerationCache::get_block_state(chunk, &pos.0)
    }
}
