// S31 subset of generated data for gameplay growth.
#[allow(
    clippy::all,
    unused_imports,
    dead_code,
    clippy::large_stack_frames,
    clippy::too_many_lines
)]
fn build_configured_features()
-> std::collections::HashMap<pumpkin_data::configured_feature::ConfiguredFeature, ConfiguredFeature>
{
    use crate::block::BlockStateCodec;
    use crate::generation::block_predicate::{
        BlockPredicate, MatchingBlockTagPredicate, NotBlockPredicate, OffsetBlocksBlockPredicate,
    };
    use crate::generation::block_state_provider::{
        BlockStateProvider, BlockStateRule, DualNoiseBlockStateProvider, NoiseBlockStateProvider,
        NoiseBlockStateProviderBase, NoiseThresholdBlockStateProvider,
        RandomizedIntBlockStateProvider, RuleBasedBlockStateProvider, SimpleStateProvider,
        WeightedBlockStateProvider,
    };
    use crate::generation::feature::features::{
        simple_block::SimpleBlockFeature,
        tree::TreeFeature,
        tree::decorator::{
            TreeDecorator, alter_ground::AlterGroundTreeDecorator,
            attached_to_leaves::AttachedToLeavesTreeDecorator,
             beehive::BeehiveTreeDecorator,

            leave_vine::LeavesVineTreeDecorator,
             trunk_vine::TrunkVineTreeDecorator,
        },
        tree::foliage::{
            FoliagePlacer, FoliageType, acacia::AcaciaFoliagePlacer, blob::BlobFoliagePlacer,
             cherry::CherryFoliagePlacer, dark_oak::DarkOakFoliagePlacer,
            fancy::LargeOakFoliagePlacer, jungle::JungleFoliagePlacer,
            mega_pine::MegaPineFoliagePlacer,  poplar::PoplarFoliagePlacer,
            random_spread::RandomSpreadFoliagePlacer, spruce::SpruceFoliagePlacer,
        },
        tree::root::{
            RootPlacer,
            mangrove::{AboveRootPlacement, MangroveRootPlacement, MangroveRootPlacer},
        },
        tree::trunk::{
            TrunkPlacer, TrunkType, bending::BendingTrunkPlacer, cherry::CherryTrunkPlacer,
            dark_oak::DarkOakTrunkPlacer, fancy::FancyTrunkPlacer, forking::ForkingTrunkPlacer,
            giant::GiantTrunkPlacer, mega_jungle::MegaJungleTrunkPlacer, poplar::PoplarTrunkPlacer,
            straight::StraightTrunkPlacer, upwards_branching::UpwardsBranchingTrunkPlacer,
        },
        vegetation_patch::VegetationPatchFeature,
    };
    use crate::generation::feature::placed_features::{Feature,PlacedFeature};
    use crate::generation::feature::size::{
        FeatureSize, FeatureSizeType, ThreeLayersFeatureSize, TwoLayersFeatureSize,
    };
    use pumpkin_data::{Block, BlockDirection};
    use pumpkin_util::DoublePerlinNoiseParametersCodec;
    use pumpkin_util::HeightMap;
    use pumpkin_util::math::float_provider::{
        ClampedNormalFloatProvider, FloatProvider, NormalFloatProvider, TrapezoidFloatProvider,
        UniformFloatProvider,
    };
    use pumpkin_util::math::int_provider::{
        BiasedToBottomIntProvider, ClampedIntProvider, ClampedNormalIntProvider,
        ConstantIntProvider, IntProvider, NormalIntProvider, TrapezoidIntProvider,
        UniformIntProvider, WeightedEntry, WeightedListIntProvider,
    };
    use pumpkin_util::math::pool::Weighted;
    use pumpkin_util::math::vector3::Vector3;
    use pumpkin_util::y_offset::{AboveBottom, Absolute, BelowTop, RelativeToSeaLevel, YOffset};
    let mut map = std::collections::HashMap::new();
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: Acacia , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: ACACIA_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 5u8 , height_rand_a : 2u8 , height_rand_b : 2u8 , r#type : TrunkType :: Forking (ForkingTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: ACACIA_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Acacia (AcaciaFoliagePlacer) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::AzaleaTree,
        ConfiguredFeature::Tree(Box::new(TreeFeature {
            trunk_provider: BlockStateProvider::Simple(SimpleStateProvider {
                state: {
                    let mut props = std::collections::HashMap::new();
                    props.insert("axis".to_string(), "y".to_string());
                    BlockStateCodec {
                        name: &pumpkin_data::Block::OAK_LOG,
                        properties: Some(props),
                    }
                    .get_state()
                },
            }),
            trunk_placer: TrunkPlacer {
                base_height: 4u8,
                height_rand_a: 2u8,
                height_rand_b: 0u8,
                r#type: TrunkType::Bending(BendingTrunkPlacer {
                    min_height_for_leaves: 3u32,
                    bend_length: IntProvider::Object(NormalIntProvider::Uniform(
                        UniformIntProvider {
                            min_inclusive: 1i32,
                            max_inclusive: 2i32,
                        },
                    )),
                }),
            },
            foliage_provider: BlockStateProvider::Weighted(WeightedBlockStateProvider {
                entries: vec![
                    Weighted {
                        data: pumpkin_data::Block::AZALEA_LEAVES.default_state,
                        weight: 3i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::FLOWERING_AZALEA_LEAVES.default_state,
                        weight: 1i32,
                    },
                ],
            }),
            foliage_placer: FoliagePlacer {
                radius: IntProvider::Constant(3i32),
                offset: IntProvider::Constant(0i32),
                r#type: FoliageType::RandomSpread(RandomSpreadFoliagePlacer {
                    foliage_height: IntProvider::Constant(2i32),
                    leaf_placement_attempts: 50i32,
                }),
            },
            minimum_size: FeatureSize {
                min_clipped_height: None,
                r#type: FeatureSizeType::TwoLayersFeatureSize(TwoLayersFeatureSize {
                    limit: 1u8,
                    lower_size: 0u8,
                    upper_size: 1u8,
                }),
            },
            ignore_vines: false,
            below_trunk_provider: BlockStateProvider::Simple(SimpleStateProvider {
                state: pumpkin_data::Block::ROOTED_DIRT.default_state,
            }),
            decorators: vec![],
            root_placer: None,
        })),
    );
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: Birch , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: BIRCH_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 5u8 , height_rand_a : 2u8 , height_rand_b : 0u8 , r#type : TrunkType :: Straight (StraightTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: BIRCH_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Blob (BlobFoliagePlacer { height : 3i32 }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 1u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: BirchBees005 , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: BIRCH_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 5u8 , height_rand_a : 2u8 , height_rand_b : 0u8 , r#type : TrunkType :: Straight (StraightTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: BIRCH_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Blob (BlobFoliagePlacer { height : 3i32 }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 1u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: Beehive (BeehiveTreeDecorator { probability : 0.05f32 })] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: Cherry , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: CHERRY_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 7u8 , height_rand_a : 1u8 , height_rand_b : 0u8 , r#type : TrunkType :: Cherry (CherryTrunkPlacer { count : IntProvider :: Object (NormalIntProvider :: WeightedList (WeightedListIntProvider { distribution : vec ! [WeightedEntry { data : IntProvider :: Constant (1i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (2i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (3i32) , weight : 1i32 }] })) , horizontal_length : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 2i32 , max_inclusive : 4i32 })) , start_offset_from_top : UniformIntProvider { min_inclusive : - 4i32 , max_inclusive : - 3i32 } , end_offset_from_top : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : - 1i32 , max_inclusive : 0i32 })) , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: CHERRY_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (4i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Cherry (CherryFoliagePlacer { height : IntProvider :: Constant (5i32) , wide_bottom_layer_hole_chance : 0.25f32 , corner_hole_chance : 0.25f32 , hanging_leaves_chance : 0.16666667f32 , hanging_leaves_extension_chance : 0.33333334f32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: CherryBees005 , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: CHERRY_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 7u8 , height_rand_a : 1u8 , height_rand_b : 0u8 , r#type : TrunkType :: Cherry (CherryTrunkPlacer { count : IntProvider :: Object (NormalIntProvider :: WeightedList (WeightedListIntProvider { distribution : vec ! [WeightedEntry { data : IntProvider :: Constant (1i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (2i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (3i32) , weight : 1i32 }] })) , horizontal_length : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 2i32 , max_inclusive : 4i32 })) , start_offset_from_top : UniformIntProvider { min_inclusive : - 4i32 , max_inclusive : - 3i32 } , end_offset_from_top : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : - 1i32 , max_inclusive : 0i32 })) , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: CHERRY_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (4i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Cherry (CherryFoliagePlacer { height : IntProvider :: Constant (5i32) , wide_bottom_layer_hole_chance : 0.25f32 , corner_hole_chance : 0.25f32 , hanging_leaves_chance : 0.16666667f32 , hanging_leaves_extension_chance : 0.33333334f32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: Beehive (BeehiveTreeDecorator { probability : 0.05f32 })] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: DarkOak , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: DARK_OAK_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 6u8 , height_rand_a : 2u8 , height_rand_b : 1u8 , r#type : TrunkType :: DarkOak (DarkOakTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: DARK_OAK_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (0i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: DarkOak (DarkOakFoliagePlacer) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: ThreeLayersFeatureSize (ThreeLayersFeatureSize { limit : 1u8 , upper_limit : 1u8 , lower_size : 0u8 , middle_size : 1u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: FancyOak , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 3u8 , height_rand_a : 11u8 , height_rand_b : 0u8 , r#type : TrunkType :: Fancy (FancyTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (4i32) , r#type : FoliageType :: Fancy (LargeOakFoliagePlacer { height : 4i32 }) } , minimum_size : FeatureSize { min_clipped_height : Some (4u8) , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 0u8 , lower_size : 0u8 , upper_size : 0u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: FancyOakBees005 , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 3u8 , height_rand_a : 11u8 , height_rand_b : 0u8 , r#type : TrunkType :: Fancy (FancyTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (4i32) , r#type : FoliageType :: Fancy (LargeOakFoliagePlacer { height : 4i32 }) } , minimum_size : FeatureSize { min_clipped_height : Some (4u8) , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 0u8 , lower_size : 0u8 , upper_size : 0u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: Beehive (BeehiveTreeDecorator { probability : 0.05f32 })] , root_placer : None , }))) ;
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerCherry,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Weighted(WeightedBlockStateProvider {
                entries: vec![
                    Weighted {
                        data: pumpkin_data::Block::PINK_PETALS.default_state,
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "1".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "1".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "1".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "north".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "north".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "north".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::PINK_PETALS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                ],
            }),
            schedule_tick: None,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerDefault,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Weighted(WeightedBlockStateProvider {
                entries: vec![
                    Weighted {
                        data: pumpkin_data::Block::POPPY.default_state,
                        weight: 2i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::DANDELION.default_state,
                        weight: 1i32,
                    },
                ],
            }),
            schedule_tick: None,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerFlowerForest,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::NoiseProvider(NoiseBlockStateProvider {
                base: NoiseBlockStateProviderBase {
                    seed: 2345i64,
                    noise: DoublePerlinNoiseParametersCodec {
                        first_octave: 0i32,
                        amplitudes: vec![1f64],
                    },
                    scale: 0.020833334f32,
                },
                states: vec![
                    pumpkin_data::Block::DANDELION.default_state,
                    pumpkin_data::Block::POPPY.default_state,
                    pumpkin_data::Block::ALLIUM.default_state,
                    pumpkin_data::Block::AZURE_BLUET.default_state,
                    pumpkin_data::Block::RED_TULIP.default_state,
                    pumpkin_data::Block::ORANGE_TULIP.default_state,
                    pumpkin_data::Block::WHITE_TULIP.default_state,
                    pumpkin_data::Block::PINK_TULIP.default_state,
                    pumpkin_data::Block::OXEYE_DAISY.default_state,
                    pumpkin_data::Block::CORNFLOWER.default_state,
                    pumpkin_data::Block::LILY_OF_THE_VALLEY.default_state,
                ],
            }),
            schedule_tick: None,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerMeadow,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::DualNoise(DualNoiseBlockStateProvider {
                base: NoiseBlockStateProvider {
                    base: NoiseBlockStateProviderBase {
                        seed: 2345i64,
                        noise: DoublePerlinNoiseParametersCodec {
                            first_octave: -3i32,
                            amplitudes: vec![1f64],
                        },
                        scale: 1f32,
                    },
                    states: vec![
                        pumpkin_data::Block::TALL_GRASS.default_state,
                        pumpkin_data::Block::ALLIUM.default_state,
                        pumpkin_data::Block::POPPY.default_state,
                        pumpkin_data::Block::AZURE_BLUET.default_state,
                        pumpkin_data::Block::DANDELION.default_state,
                        pumpkin_data::Block::CORNFLOWER.default_state,
                        pumpkin_data::Block::OXEYE_DAISY.default_state,
                        pumpkin_data::Block::SHORT_GRASS.default_state,
                    ],
                },
                variety: [1u32, 3u32],
                slow_noise: DoublePerlinNoiseParametersCodec {
                    first_octave: -10i32,
                    amplitudes: vec![1f64],
                },
                slow_scale: 1f64,
            }),
            schedule_tick: None,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerPaleGarden,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Simple(SimpleStateProvider {
                state: pumpkin_data::Block::CLOSED_EYEBLOSSOM.default_state,
            }),
            schedule_tick: Some(true),
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerPlain,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::NoiseThreshold(NoiseThresholdBlockStateProvider {
                base: NoiseBlockStateProviderBase {
                    seed: 2345i64,
                    noise: DoublePerlinNoiseParametersCodec {
                        first_octave: 0i32,
                        amplitudes: vec![1f64],
                    },
                    scale: 0.005f32,
                },
                threshold: -0.8f32,
                high_chance: 0.33333334f32,
                default_state: pumpkin_data::Block::DANDELION.default_state,
                low_states: vec![
                    pumpkin_data::Block::ORANGE_TULIP.default_state,
                    pumpkin_data::Block::RED_TULIP.default_state,
                    pumpkin_data::Block::PINK_TULIP.default_state,
                    pumpkin_data::Block::WHITE_TULIP.default_state,
                ],
                high_states: vec![
                    pumpkin_data::Block::POPPY.default_state,
                    pumpkin_data::Block::AZURE_BLUET.default_state,
                    pumpkin_data::Block::OXEYE_DAISY.default_state,
                    pumpkin_data::Block::CORNFLOWER.default_state,
                ],
            }),
            schedule_tick: None,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::FlowerSwamp,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Simple(SimpleStateProvider {
                state: pumpkin_data::Block::BLUE_ORCHID.default_state,
            }),
            schedule_tick: None,
        }),
    );
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: JungleTreeNoVine , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: JUNGLE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 4u8 , height_rand_a : 8u8 , height_rand_b : 0u8 , r#type : TrunkType :: Straight (StraightTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: JUNGLE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Blob (BlobFoliagePlacer { height : 3i32 }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 1u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: Mangrove , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 2u8 , height_rand_a : 1u8 , height_rand_b : 4u8 , r#type : TrunkType :: UpwardsBranching (UpwardsBranchingTrunkPlacer { extra_branch_steps : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 4i32 })) , place_branch_per_log_probability : 0.5f32 , extra_branch_length : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 0i32 , max_inclusive : 1i32 })) , can_grow_through : & pumpkin_data :: tag :: Block :: MINECRAFT_MANGROVE_LOGS_CAN_GROW_THROUGH . 1 , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (3i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: RandomSpread (RandomSpreadFoliagePlacer { foliage_height : IntProvider :: Constant (2i32) , leaf_placement_attempts : 70i32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 2u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: LeaveVine (LeavesVineTreeDecorator { probability : 0.125f32 }) , TreeDecorator :: AttachedToLeaves (AttachedToLeavesTreeDecorator { probability : 0.14f32 , exclusion_radius_xz : 1i32 , exclusion_radius_y : 0i32 , block_provider : BlockStateProvider :: RandomizedInt (RandomizedIntBlockStateProvider { source : Box :: new (BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("age" . to_string () , "0" . to_string ()) ; props . insert ("hanging" . to_string () , "true" . to_string ()) ; props . insert ("stage" . to_string () , "0" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_PROPAGULE , properties : Some (props) , } . get_state () } })) , property : pumpkin_data :: block_properties :: PropertyKey :: Age , values : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 0i32 , max_inclusive : 4i32 })) , }) , required_empty_blocks : 2i32 , directions : vec ! [BlockDirection :: Down] , }) , TreeDecorator :: Beehive (BeehiveTreeDecorator { probability : 0.01f32 })] , root_placer : Some (RootPlacer :: Mangrove (MangroveRootPlacer { trunk_offset_y : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 3i32 })) , root_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_ROOTS , properties : Some (props) , } . get_state () } }) , above_root_placement : Some (AboveRootPlacement { above_root_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: MOSS_CARPET . default_state }) , above_root_placement_chance : 0.5f32 , }) , mangrove_root_placement : MangroveRootPlacement { can_grow_through : & pumpkin_data :: tag :: Block :: MINECRAFT_MANGROVE_ROOTS_CAN_GROW_THROUGH . 1 , muddy_roots_in : const { & [pumpkin_data :: BlockId :: MUD . as_u16 () , pumpkin_data :: BlockId :: MUDDY_MANGROVE_ROOTS . as_u16 ()] } , muddy_roots_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MUDDY_MANGROVE_ROOTS , properties : Some (props) , } . get_state () } }) , max_root_width : 8i32 , max_root_length : 15i32 , random_skew_chance : 0.2f32 , } , })) , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: MegaJungleTree , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: JUNGLE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 10u8 , height_rand_a : 2u8 , height_rand_b : 19u8 , r#type : TrunkType :: MegaJungle (MegaJungleTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: JUNGLE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Jungle (JungleFoliagePlacer { height : 2i32 }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 1u8 , upper_size : 2u8 , }) } , ignore_vines : false , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: TrunkVine (TrunkVineTreeDecorator) , TreeDecorator :: LeaveVine (LeavesVineTreeDecorator { probability : 0.25f32 })] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: MegaPine , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: SPRUCE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 13u8 , height_rand_a : 2u8 , height_rand_b : 14u8 , r#type : TrunkType :: Giant (GiantTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: SPRUCE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (0i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: MegaPine (MegaPineFoliagePlacer { crown_height : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 3i32 , max_inclusive : 7i32 })) }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 1u8 , upper_size : 2u8 , }) } , ignore_vines : false , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: AlterGround (AlterGroundTreeDecorator { provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_BENEATH_TREE_PODZOL_REPLACEABLE , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("snowy" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: PODZOL , properties : Some (props) , } . get_state () } }) }] , }) })] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: MegaSpruce , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: SPRUCE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 13u8 , height_rand_a : 2u8 , height_rand_b : 14u8 , r#type : TrunkType :: Giant (GiantTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: SPRUCE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (0i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: MegaPine (MegaPineFoliagePlacer { crown_height : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 13i32 , max_inclusive : 17i32 })) }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 1u8 , upper_size : 2u8 , }) } , ignore_vines : false , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: AlterGround (AlterGroundTreeDecorator { provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_BENEATH_TREE_PODZOL_REPLACEABLE , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("snowy" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: PODZOL , properties : Some (props) , } . get_state () } }) }] , }) })] , root_placer : None , }))) ;
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::MossPatchBonemeal,
        ConfiguredFeature::VegetationPatch(vegetation_patch::VegetationPatchFeature {
            replaceable: BlockPredicate::MatchingBlockTag(MatchingBlockTagPredicate {
                offset: OffsetBlocksBlockPredicate { offset: None },
                tag: pumpkin_data::tag::Block::MINECRAFT_MOSS_REPLACEABLE,
            }),
            ground_state: BlockStateProvider::Simple(SimpleStateProvider {
                state: pumpkin_data::Block::MOSS_BLOCK.default_state,
            }),
            vegetation_feature: Box::new(PlacedFeature {
                feature: Feature::Named(
                    pumpkin_data::configured_feature::ConfiguredFeature::MossVegetation,
                ),

            }),
            surface: pumpkin_util::math::vertical_surface_type::VerticalSurfaceType::Floor,
            depth: IntProvider::Constant(1i32),
            extra_bottom_block_chance: 0f32,
            vertical_range: 5i32,
            vegetation_chance: 0.6f32,
            xz_radius: IntProvider::Object(NormalIntProvider::Uniform(UniformIntProvider {
                min_inclusive: 1i32,
                max_inclusive: 2i32,
            })),
            extra_edge_column_chance: 0.75f32,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::MossVegetation,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Weighted(WeightedBlockStateProvider {
                entries: vec![
                    Weighted {
                        data: pumpkin_data::Block::FLOWERING_AZALEA.default_state,
                        weight: 4i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::AZALEA.default_state,
                        weight: 7i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::MOSS_CARPET.default_state,
                        weight: 25i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::SHORT_GRASS.default_state,
                        weight: 50i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::TALL_GRASS.default_state,
                        weight: 10i32,
                    },
                ],
            }),
            schedule_tick: None,
        }),
    );
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: Oak , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 4u8 , height_rand_a : 2u8 , height_rand_b : 0u8 , r#type : TrunkType :: Straight (StraightTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Blob (BlobFoliagePlacer { height : 3i32 }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 1u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: OakBees005 , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 4u8 , height_rand_a : 2u8 , height_rand_b : 0u8 , r#type : TrunkType :: Straight (StraightTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: OAK_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (2i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Blob (BlobFoliagePlacer { height : 3i32 }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 1u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: Beehive (BeehiveTreeDecorator { probability : 0.05f32 })] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: OrangePoplar , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: POPLAR_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 7u8 , height_rand_a : 4u8 , height_rand_b : 0u8 , r#type : TrunkType :: Poplar (PoplarTrunkPlacer { trunk_height_above_branches : IntProvider :: Constant (4i32) , branch_amount : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 4i32 })) , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: ORANGE_POPLAR_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Object (NormalIntProvider :: WeightedList (WeightedListIntProvider { distribution : vec ! [WeightedEntry { data : IntProvider :: Constant (5i32) , weight : 5i32 } , WeightedEntry { data : IntProvider :: Constant (6i32) , weight : 5i32 } , WeightedEntry { data : IntProvider :: Constant (7i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (8i32) , weight : 1i32 }] })) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Poplar (PoplarFoliagePlacer { height : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 5i32 , max_inclusive : 6i32 })) , side_hole_chance : 0.15f32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::PaleMossPatchBonemeal,
        ConfiguredFeature::VegetationPatch(vegetation_patch::VegetationPatchFeature {
            replaceable: BlockPredicate::MatchingBlockTag(MatchingBlockTagPredicate {
                offset: OffsetBlocksBlockPredicate { offset: None },
                tag: pumpkin_data::tag::Block::MINECRAFT_MOSS_REPLACEABLE,
            }),
            ground_state: BlockStateProvider::Simple(SimpleStateProvider {
                state: pumpkin_data::Block::PALE_MOSS_BLOCK.default_state,
            }),
            vegetation_feature: Box::new(PlacedFeature {
                feature: Feature::Named(
                    pumpkin_data::configured_feature::ConfiguredFeature::PaleMossVegetation,
                ),

            }),
            surface: pumpkin_util::math::vertical_surface_type::VerticalSurfaceType::Floor,
            depth: IntProvider::Constant(1i32),
            extra_bottom_block_chance: 0f32,
            vertical_range: 5i32,
            vegetation_chance: 0.6f32,
            xz_radius: IntProvider::Object(NormalIntProvider::Uniform(UniformIntProvider {
                min_inclusive: 1i32,
                max_inclusive: 2i32,
            })),
            extra_edge_column_chance: 0.75f32,
        }),
    );
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::PaleMossVegetation,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Weighted(WeightedBlockStateProvider {
                entries: vec![
                    Weighted {
                        data: pumpkin_data::Block::PALE_MOSS_CARPET.default_state,
                        weight: 25i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::SHORT_GRASS.default_state,
                        weight: 25i32,
                    },
                    Weighted {
                        data: pumpkin_data::Block::TALL_GRASS.default_state,
                        weight: 10i32,
                    },
                ],
            }),
            schedule_tick: None,
        }),
    );
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: PaleOakBonemeal , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: PALE_OAK_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 6u8 , height_rand_a : 2u8 , height_rand_b : 1u8 , r#type : TrunkType :: DarkOak (DarkOakTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: PALE_OAK_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (0i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: DarkOak (DarkOakFoliagePlacer) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: ThreeLayersFeatureSize (ThreeLayersFeatureSize { limit : 1u8 , upper_limit : 1u8 , lower_size : 0u8 , middle_size : 1u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: RedPoplar , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: POPLAR_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 7u8 , height_rand_a : 4u8 , height_rand_b : 0u8 , r#type : TrunkType :: Poplar (PoplarTrunkPlacer { trunk_height_above_branches : IntProvider :: Constant (4i32) , branch_amount : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 4i32 })) , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: RED_POPLAR_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Object (NormalIntProvider :: WeightedList (WeightedListIntProvider { distribution : vec ! [WeightedEntry { data : IntProvider :: Constant (5i32) , weight : 5i32 } , WeightedEntry { data : IntProvider :: Constant (6i32) , weight : 5i32 } , WeightedEntry { data : IntProvider :: Constant (7i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (8i32) , weight : 1i32 }] })) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Poplar (PoplarFoliagePlacer { height : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 5i32 , max_inclusive : 6i32 })) , side_hole_chance : 0.15f32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: Spruce , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: SPRUCE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 5u8 , height_rand_a : 2u8 , height_rand_b : 1u8 , r#type : TrunkType :: Straight (StraightTrunkPlacer) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: SPRUCE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 2i32 , max_inclusive : 3i32 })) , offset : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 0i32 , max_inclusive : 2i32 })) , r#type : FoliageType :: Spruce (SpruceFoliagePlacer { trunk_height : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 2i32 })) }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 2u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: TallMangrove , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 4u8 , height_rand_a : 1u8 , height_rand_b : 9u8 , r#type : TrunkType :: UpwardsBranching (UpwardsBranchingTrunkPlacer { extra_branch_steps : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 6i32 })) , place_branch_per_log_probability : 0.5f32 , extra_branch_length : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 0i32 , max_inclusive : 1i32 })) , can_grow_through : & pumpkin_data :: tag :: Block :: MINECRAFT_MANGROVE_LOGS_CAN_GROW_THROUGH . 1 , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Constant (3i32) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: RandomSpread (RandomSpreadFoliagePlacer { foliage_height : IntProvider :: Constant (2i32) , leaf_placement_attempts : 70i32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 3u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [TreeDecorator :: LeaveVine (LeavesVineTreeDecorator { probability : 0.125f32 }) , TreeDecorator :: AttachedToLeaves (AttachedToLeavesTreeDecorator { probability : 0.14f32 , exclusion_radius_xz : 1i32 , exclusion_radius_y : 0i32 , block_provider : BlockStateProvider :: RandomizedInt (RandomizedIntBlockStateProvider { source : Box :: new (BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("age" . to_string () , "0" . to_string ()) ; props . insert ("hanging" . to_string () , "true" . to_string ()) ; props . insert ("stage" . to_string () , "0" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_PROPAGULE , properties : Some (props) , } . get_state () } })) , property : pumpkin_data :: block_properties :: PropertyKey :: Age , values : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 0i32 , max_inclusive : 4i32 })) , }) , required_empty_blocks : 2i32 , directions : vec ! [BlockDirection :: Down] , }) , TreeDecorator :: Beehive (BeehiveTreeDecorator { probability : 0.01f32 })] , root_placer : Some (RootPlacer :: Mangrove (MangroveRootPlacer { trunk_offset_y : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 3i32 , max_inclusive : 7i32 })) , root_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MANGROVE_ROOTS , properties : Some (props) , } . get_state () } }) , above_root_placement : Some (AboveRootPlacement { above_root_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: MOSS_CARPET . default_state }) , above_root_placement_chance : 0.5f32 , }) , mangrove_root_placement : MangroveRootPlacement { can_grow_through : & pumpkin_data :: tag :: Block :: MINECRAFT_MANGROVE_ROOTS_CAN_GROW_THROUGH . 1 , muddy_roots_in : const { & [pumpkin_data :: BlockId :: MUD . as_u16 () , pumpkin_data :: BlockId :: MUDDY_MANGROVE_ROOTS . as_u16 ()] } , muddy_roots_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: MUDDY_MANGROVE_ROOTS , properties : Some (props) , } . get_state () } }) , max_root_width : 8i32 , max_root_length : 15i32 , random_skew_chance : 0.2f32 , } , })) , }))) ;
    map.insert(
        pumpkin_data::configured_feature::ConfiguredFeature::Wildflower,
        ConfiguredFeature::SimpleBlock(SimpleBlockFeature {
            to_place: BlockStateProvider::Weighted(WeightedBlockStateProvider {
                entries: vec![
                    Weighted {
                        data: pumpkin_data::Block::WILDFLOWERS.default_state,
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "1".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "1".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "1".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "north".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "2".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "north".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "3".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "north".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "east".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "south".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                    Weighted {
                        data: {
                            let mut props = std::collections::HashMap::new();
                            props.insert("facing".to_string(), "west".to_string());
                            props.insert("flower_amount".to_string(), "4".to_string());
                            BlockStateCodec {
                                name: &pumpkin_data::Block::WILDFLOWERS,
                                properties: Some(props),
                            }
                            .get_state()
                        },
                        weight: 1i32,
                    },
                ],
            }),
            schedule_tick: None,
        }),
    );
    map . insert (pumpkin_data :: configured_feature :: ConfiguredFeature :: YellowPoplar , ConfiguredFeature :: Tree (Box :: new (TreeFeature { trunk_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("axis" . to_string () , "y" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: POPLAR_LOG , properties : Some (props) , } . get_state () } }) , trunk_placer : TrunkPlacer { base_height : 7u8 , height_rand_a : 4u8 , height_rand_b : 0u8 , r#type : TrunkType :: Poplar (PoplarTrunkPlacer { trunk_height_above_branches : IntProvider :: Constant (4i32) , branch_amount : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 1i32 , max_inclusive : 4i32 })) , }) , } , foliage_provider : BlockStateProvider :: Simple (SimpleStateProvider { state : { let mut props = std :: collections :: HashMap :: new () ; props . insert ("distance" . to_string () , "7" . to_string ()) ; props . insert ("persistent" . to_string () , "false" . to_string ()) ; props . insert ("waterlogged" . to_string () , "false" . to_string ()) ; BlockStateCodec { name : & pumpkin_data :: Block :: YELLOW_POPLAR_LEAVES , properties : Some (props) , } . get_state () } }) , foliage_placer : FoliagePlacer { radius : IntProvider :: Object (NormalIntProvider :: WeightedList (WeightedListIntProvider { distribution : vec ! [WeightedEntry { data : IntProvider :: Constant (5i32) , weight : 5i32 } , WeightedEntry { data : IntProvider :: Constant (6i32) , weight : 5i32 } , WeightedEntry { data : IntProvider :: Constant (7i32) , weight : 1i32 } , WeightedEntry { data : IntProvider :: Constant (8i32) , weight : 1i32 }] })) , offset : IntProvider :: Constant (0i32) , r#type : FoliageType :: Poplar (PoplarFoliagePlacer { height : IntProvider :: Object (NormalIntProvider :: Uniform (UniformIntProvider { min_inclusive : 5i32 , max_inclusive : 6i32 })) , side_hole_chance : 0.15f32 , }) } , minimum_size : FeatureSize { min_clipped_height : None , r#type : FeatureSizeType :: TwoLayersFeatureSize (TwoLayersFeatureSize { limit : 1u8 , lower_size : 0u8 , upper_size : 2u8 , }) } , ignore_vines : true , below_trunk_provider : BlockStateProvider :: Rule (RuleBasedBlockStateProvider { fallback : None , rules : vec ! [BlockStateRule { if_true : BlockPredicate :: Not (NotBlockPredicate { predicate : Box :: new (BlockPredicate :: MatchingBlockTag (MatchingBlockTagPredicate { offset : OffsetBlocksBlockPredicate { offset : None } , tag : pumpkin_data :: tag :: Block :: MINECRAFT_CANNOT_REPLACE_BELOW_TREE_TRUNK , })) , }) , then : BlockStateProvider :: Simple (SimpleStateProvider { state : pumpkin_data :: Block :: DIRT . default_state }) }] , }) , decorators : vec ! [] , root_placer : None , }))) ;
    map
}
