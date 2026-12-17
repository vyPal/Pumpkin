//! Runtime structure block NBT and palette resolution for existing worlds.
mod block_state_resolver;
mod cache;
mod structure_template;
pub use block_state_resolver::BlockStateResolver;
pub use cache::{TemplateCache, all_embedded_datapack_names, get_template, global_cache};
use pumpkin_data::BlockStateId;
pub use pumpkin_data::{BlockState, Mirror as BlockMirror, Rotation as BlockRotation};
use pumpkin_nbt::compound::NbtCompound;
use pumpkin_util::{HeightMap, math::vector3::Vector3};
pub use structure_template::{
    JigsawBlockInfo, Palette, PaletteEntry, SimplePalette, StructureBlockInfo, StructureEntityInfo,
    StructurePlaceSettings, StructureTemplate, TemplateBlock, TemplateEntity,
};
pub trait BlockPlacer {
    fn get_block_state(&self, pos: &Vector3<i32>) -> BlockStateId;
    fn set_block_state(&mut self, pos: &Vector3<i32>, state: &BlockState);
    fn add_block_entity(&mut self, nbt: NbtCompound);
    fn add_template_entity(&mut self, _nbt: NbtCompound, _finalize: bool) {}
    /// The first free y above the heightmap column, like vanilla `LevelReader.getHeight`, or
    /// `None` if this placer has no such heightmap.
    fn get_height(&self, heightmap: HeightMap, x: i32, z: i32) -> Option<i32>;
}
