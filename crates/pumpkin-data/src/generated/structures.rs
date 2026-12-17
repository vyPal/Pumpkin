// Runtime structure identifiers and mob spawn overrides from the generated data.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StructureKeys {
    PillagerOutpost,
    Mineshaft,
    MineshaftMesa,
    Mansion,
    JunglePyramid,
    DesertPyramid,
    Igloo,
    Shipwreck,
    ShipwreckBeached,
    SwampHut,
    Stronghold,
    Monument,
    OceanRuinCold,
    OceanRuinWarm,
    Fortress,
    NetherFossil,
    EndCity,
    BuriedTreasure,
    BastionRemnant,
    VillagePlains,
    VillageDesert,
    VillageSavanna,
    VillageSnowy,
    VillageTaiga,
    RuinedPortal,
    RuinedPortalDesert,
    RuinedPortalJungle,
    RuinedPortalSwamp,
    RuinedPortalMountain,
    RuinedPortalOcean,
    RuinedPortalNether,
    AncientCity,
    TrailRuins,
    TrialChambers,
    AbandonedCampBambooJungle,
    AbandonedCampBirchForest,
    AbandonedCampCherryGrove,
    AbandonedCampDappledForest,
    AbandonedCampFlowerForest,
    AbandonedCampForest,
    AbandonedCampMeadow,
    AbandonedCampOldGrowthBirchForest,
    AbandonedCampOldGrowthPineTaiga,
    AbandonedCampOldGrowthSpruceTaiga,
    AbandonedCampPaleGarden,
    AbandonedCampSavanna,
    AbandonedCampSnowyTaiga,
    AbandonedCampSparseJungle,
    AbandonedCampSwamp,
    AbandonedCampTaiga,
    AbandonedCampWindsweptForest,
    AbandonedCampWoodedBadlands,
}
impl StructureKeys {
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.strip_prefix("minecraft:").unwrap_or(name);
        match name {
            "abandoned_camp_bamboo_jungle" => Some(Self::AbandonedCampBambooJungle),
            "abandoned_camp_birch_forest" => Some(Self::AbandonedCampBirchForest),
            "abandoned_camp_cherry_grove" => Some(Self::AbandonedCampCherryGrove),
            "abandoned_camp_dappled_forest" => Some(Self::AbandonedCampDappledForest),
            "abandoned_camp_flower_forest" => Some(Self::AbandonedCampFlowerForest),
            "abandoned_camp_forest" => Some(Self::AbandonedCampForest),
            "abandoned_camp_meadow" => Some(Self::AbandonedCampMeadow),
            "abandoned_camp_old_growth_birch_forest" => {
                Some(Self::AbandonedCampOldGrowthBirchForest)
            }
            "abandoned_camp_old_growth_pine_taiga" => Some(Self::AbandonedCampOldGrowthPineTaiga),
            "abandoned_camp_old_growth_spruce_taiga" => {
                Some(Self::AbandonedCampOldGrowthSpruceTaiga)
            }
            "abandoned_camp_pale_garden" => Some(Self::AbandonedCampPaleGarden),
            "abandoned_camp_savanna" => Some(Self::AbandonedCampSavanna),
            "abandoned_camp_snowy_taiga" => Some(Self::AbandonedCampSnowyTaiga),
            "abandoned_camp_sparse_jungle" => Some(Self::AbandonedCampSparseJungle),
            "abandoned_camp_swamp" => Some(Self::AbandonedCampSwamp),
            "abandoned_camp_taiga" => Some(Self::AbandonedCampTaiga),
            "abandoned_camp_windswept_forest" => Some(Self::AbandonedCampWindsweptForest),
            "abandoned_camp_wooded_badlands" => Some(Self::AbandonedCampWoodedBadlands),
            "ancient_city" => Some(Self::AncientCity),
            "bastion_remnant" => Some(Self::BastionRemnant),
            "buried_treasure" => Some(Self::BuriedTreasure),
            "desert_pyramid" => Some(Self::DesertPyramid),
            "end_city" => Some(Self::EndCity),
            "fortress" => Some(Self::Fortress),
            "igloo" => Some(Self::Igloo),
            "jungle_pyramid" => Some(Self::JunglePyramid),
            "mansion" => Some(Self::Mansion),
            "mineshaft" => Some(Self::Mineshaft),
            "mineshaft_mesa" => Some(Self::MineshaftMesa),
            "monument" => Some(Self::Monument),
            "nether_fossil" => Some(Self::NetherFossil),
            "ocean_ruin_cold" => Some(Self::OceanRuinCold),
            "ocean_ruin_warm" => Some(Self::OceanRuinWarm),
            "pillager_outpost" => Some(Self::PillagerOutpost),
            "ruined_portal" => Some(Self::RuinedPortal),
            "ruined_portal_desert" => Some(Self::RuinedPortalDesert),
            "ruined_portal_jungle" => Some(Self::RuinedPortalJungle),
            "ruined_portal_mountain" => Some(Self::RuinedPortalMountain),
            "ruined_portal_nether" => Some(Self::RuinedPortalNether),
            "ruined_portal_ocean" => Some(Self::RuinedPortalOcean),
            "ruined_portal_swamp" => Some(Self::RuinedPortalSwamp),
            "shipwreck" => Some(Self::Shipwreck),
            "shipwreck_beached" => Some(Self::ShipwreckBeached),
            "stronghold" => Some(Self::Stronghold),
            "swamp_hut" => Some(Self::SwampHut),
            "trail_ruins" => Some(Self::TrailRuins),
            "trial_chambers" => Some(Self::TrialChambers),
            "village_desert" => Some(Self::VillageDesert),
            "village_plains" => Some(Self::VillagePlains),
            "village_savanna" => Some(Self::VillageSavanna),
            "village_snowy" => Some(Self::VillageSnowy),
            "village_taiga" => Some(Self::VillageTaiga),
            _ => None,
        }
    }
    #[must_use]
    pub const fn to_name(&self) -> &'static str {
        match self {
            Self::AbandonedCampBambooJungle => "abandoned_camp_bamboo_jungle",
            Self::AbandonedCampBirchForest => "abandoned_camp_birch_forest",
            Self::AbandonedCampCherryGrove => "abandoned_camp_cherry_grove",
            Self::AbandonedCampDappledForest => "abandoned_camp_dappled_forest",
            Self::AbandonedCampFlowerForest => "abandoned_camp_flower_forest",
            Self::AbandonedCampForest => "abandoned_camp_forest",
            Self::AbandonedCampMeadow => "abandoned_camp_meadow",
            Self::AbandonedCampOldGrowthBirchForest => "abandoned_camp_old_growth_birch_forest",
            Self::AbandonedCampOldGrowthPineTaiga => "abandoned_camp_old_growth_pine_taiga",
            Self::AbandonedCampOldGrowthSpruceTaiga => "abandoned_camp_old_growth_spruce_taiga",
            Self::AbandonedCampPaleGarden => "abandoned_camp_pale_garden",
            Self::AbandonedCampSavanna => "abandoned_camp_savanna",
            Self::AbandonedCampSnowyTaiga => "abandoned_camp_snowy_taiga",
            Self::AbandonedCampSparseJungle => "abandoned_camp_sparse_jungle",
            Self::AbandonedCampSwamp => "abandoned_camp_swamp",
            Self::AbandonedCampTaiga => "abandoned_camp_taiga",
            Self::AbandonedCampWindsweptForest => "abandoned_camp_windswept_forest",
            Self::AbandonedCampWoodedBadlands => "abandoned_camp_wooded_badlands",
            Self::AncientCity => "ancient_city",
            Self::BastionRemnant => "bastion_remnant",
            Self::BuriedTreasure => "buried_treasure",
            Self::DesertPyramid => "desert_pyramid",
            Self::EndCity => "end_city",
            Self::Fortress => "fortress",
            Self::Igloo => "igloo",
            Self::JunglePyramid => "jungle_pyramid",
            Self::Mansion => "mansion",
            Self::Mineshaft => "mineshaft",
            Self::MineshaftMesa => "mineshaft_mesa",
            Self::Monument => "monument",
            Self::NetherFossil => "nether_fossil",
            Self::OceanRuinCold => "ocean_ruin_cold",
            Self::OceanRuinWarm => "ocean_ruin_warm",
            Self::PillagerOutpost => "pillager_outpost",
            Self::RuinedPortal => "ruined_portal",
            Self::RuinedPortalDesert => "ruined_portal_desert",
            Self::RuinedPortalJungle => "ruined_portal_jungle",
            Self::RuinedPortalMountain => "ruined_portal_mountain",
            Self::RuinedPortalNether => "ruined_portal_nether",
            Self::RuinedPortalOcean => "ruined_portal_ocean",
            Self::RuinedPortalSwamp => "ruined_portal_swamp",
            Self::Shipwreck => "shipwreck",
            Self::ShipwreckBeached => "shipwreck_beached",
            Self::Stronghold => "stronghold",
            Self::SwampHut => "swamp_hut",
            Self::TrailRuins => "trail_ruins",
            Self::TrialChambers => "trial_chambers",
            Self::VillageDesert => "village_desert",
            Self::VillagePlains => "village_plains",
            Self::VillageSavanna => "village_savanna",
            Self::VillageSnowy => "village_snowy",
            Self::VillageTaiga => "village_taiga",
        }
    }
    #[must_use]
    pub const fn all_names() -> &'static [&'static str] {
        &[
            "minecraft:abandoned_camp_bamboo_jungle",
            "minecraft:abandoned_camp_birch_forest",
            "minecraft:abandoned_camp_cherry_grove",
            "minecraft:abandoned_camp_dappled_forest",
            "minecraft:abandoned_camp_flower_forest",
            "minecraft:abandoned_camp_forest",
            "minecraft:abandoned_camp_meadow",
            "minecraft:abandoned_camp_old_growth_birch_forest",
            "minecraft:abandoned_camp_old_growth_pine_taiga",
            "minecraft:abandoned_camp_old_growth_spruce_taiga",
            "minecraft:abandoned_camp_pale_garden",
            "minecraft:abandoned_camp_savanna",
            "minecraft:abandoned_camp_snowy_taiga",
            "minecraft:abandoned_camp_sparse_jungle",
            "minecraft:abandoned_camp_swamp",
            "minecraft:abandoned_camp_taiga",
            "minecraft:abandoned_camp_windswept_forest",
            "minecraft:abandoned_camp_wooded_badlands",
            "minecraft:ancient_city",
            "minecraft:bastion_remnant",
            "minecraft:buried_treasure",
            "minecraft:desert_pyramid",
            "minecraft:end_city",
            "minecraft:fortress",
            "minecraft:igloo",
            "minecraft:jungle_pyramid",
            "minecraft:mansion",
            "minecraft:mineshaft",
            "minecraft:mineshaft_mesa",
            "minecraft:monument",
            "minecraft:nether_fossil",
            "minecraft:ocean_ruin_cold",
            "minecraft:ocean_ruin_warm",
            "minecraft:pillager_outpost",
            "minecraft:ruined_portal",
            "minecraft:ruined_portal_desert",
            "minecraft:ruined_portal_jungle",
            "minecraft:ruined_portal_mountain",
            "minecraft:ruined_portal_nether",
            "minecraft:ruined_portal_ocean",
            "minecraft:ruined_portal_swamp",
            "minecraft:shipwreck",
            "minecraft:shipwreck_beached",
            "minecraft:stronghold",
            "minecraft:swamp_hut",
            "minecraft:trail_ruins",
            "minecraft:trial_chambers",
            "minecraft:village_desert",
            "minecraft:village_plains",
            "minecraft:village_savanna",
            "minecraft:village_snowy",
            "minecraft:village_taiga",
        ]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundingBoxType {
    Piece,
    Full,
}
#[derive(Clone, Copy, Debug)]
pub struct SpawnOverride {
    pub category: &'static crate::entity::MobCategory,
    pub bounding_box: BoundingBoxType,
    pub spawns: &'static [crate::biome::Spawner],
}
pub struct Structure {
    pub spawn_overrides: &'static [SpawnOverride],
}
impl Structure {
    pub const ABANDONED_CAMP_BAMBOO_JUNGLE: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_BIRCH_FOREST: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_CHERRY_GROVE: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_DAPPLED_FOREST: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_FLOWER_FOREST: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_FOREST: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_MEADOW: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_OLD_GROWTH_BIRCH_FOREST: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_OLD_GROWTH_PINE_TAIGA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_OLD_GROWTH_SPRUCE_TAIGA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_PALE_GARDEN: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_SAVANNA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_SNOWY_TAIGA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_SPARSE_JUNGLE: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_SWAMP: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_TAIGA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_WINDSWEPT_FOREST: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ABANDONED_CAMP_WOODED_BADLANDS: Self = Structure {
        spawn_overrides: &[],
    };
    pub const ANCIENT_CITY: Self = Structure {
        spawn_overrides: &[
            SpawnOverride {
                category: &crate::entity::MobCategory::AMBIENT,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::AXOLOTLS,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::CREATURE,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::MISC,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::MONSTER,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::UNDERGROUND_WATER_CREATURE,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::WATER_AMBIENT,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::WATER_CREATURE,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
        ],
    };
    pub const BASTION_REMNANT: Self = Structure {
        spawn_overrides: &[],
    };
    pub const BURIED_TREASURE: Self = Structure {
        spawn_overrides: &[],
    };
    pub const DESERT_PYRAMID: Self = Structure {
        spawn_overrides: &[],
    };
    pub const END_CITY: Self = Structure {
        spawn_overrides: &[],
    };
    pub const FORTRESS: Self = Structure {
        spawn_overrides: &[SpawnOverride {
            category: &crate::entity::MobCategory::MONSTER,
            bounding_box: BoundingBoxType::Piece,
            spawns: &[
                crate::biome::Spawner {
                    r#type: "minecraft:blaze",
                    min_count: 2i32,
                    max_count: 3i32,
                    weight: 10i32,
                },
                crate::biome::Spawner {
                    r#type: "minecraft:zombified_piglin",
                    min_count: 4i32,
                    max_count: 4i32,
                    weight: 5i32,
                },
                crate::biome::Spawner {
                    r#type: "minecraft:wither_skeleton",
                    min_count: 5i32,
                    max_count: 5i32,
                    weight: 8i32,
                },
                crate::biome::Spawner {
                    r#type: "minecraft:skeleton",
                    min_count: 5i32,
                    max_count: 5i32,
                    weight: 2i32,
                },
                crate::biome::Spawner {
                    r#type: "minecraft:magma_cube",
                    min_count: 4i32,
                    max_count: 4i32,
                    weight: 3i32,
                },
            ],
        }],
    };
    pub const IGLOO: Self = Structure {
        spawn_overrides: &[],
    };
    pub const JUNGLE_PYRAMID: Self = Structure {
        spawn_overrides: &[],
    };
    pub const MANSION: Self = Structure {
        spawn_overrides: &[],
    };
    pub const MINESHAFT: Self = Structure {
        spawn_overrides: &[],
    };
    pub const MINESHAFT_MESA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const MONUMENT: Self = Structure {
        spawn_overrides: &[
            SpawnOverride {
                category: &crate::entity::MobCategory::AXOLOTLS,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::MONSTER,
                bounding_box: BoundingBoxType::Full,
                spawns: &[crate::biome::Spawner {
                    r#type: "minecraft:guardian",
                    min_count: 2i32,
                    max_count: 4i32,
                    weight: 1i32,
                }],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::UNDERGROUND_WATER_CREATURE,
                bounding_box: BoundingBoxType::Full,
                spawns: &[],
            },
        ],
    };
    pub const NETHER_FOSSIL: Self = Structure {
        spawn_overrides: &[],
    };
    pub const OCEAN_RUIN_COLD: Self = Structure {
        spawn_overrides: &[],
    };
    pub const OCEAN_RUIN_WARM: Self = Structure {
        spawn_overrides: &[],
    };
    pub const PILLAGER_OUTPOST: Self = Structure {
        spawn_overrides: &[SpawnOverride {
            category: &crate::entity::MobCategory::MONSTER,
            bounding_box: BoundingBoxType::Full,
            spawns: &[crate::biome::Spawner {
                r#type: "minecraft:pillager",
                min_count: 1i32,
                max_count: 1i32,
                weight: 1i32,
            }],
        }],
    };
    pub const RUINED_PORTAL: Self = Structure {
        spawn_overrides: &[],
    };
    pub const RUINED_PORTAL_DESERT: Self = Structure {
        spawn_overrides: &[],
    };
    pub const RUINED_PORTAL_JUNGLE: Self = Structure {
        spawn_overrides: &[],
    };
    pub const RUINED_PORTAL_MOUNTAIN: Self = Structure {
        spawn_overrides: &[],
    };
    pub const RUINED_PORTAL_NETHER: Self = Structure {
        spawn_overrides: &[],
    };
    pub const RUINED_PORTAL_OCEAN: Self = Structure {
        spawn_overrides: &[],
    };
    pub const RUINED_PORTAL_SWAMP: Self = Structure {
        spawn_overrides: &[],
    };
    pub const SHIPWRECK: Self = Structure {
        spawn_overrides: &[],
    };
    pub const SHIPWRECK_BEACHED: Self = Structure {
        spawn_overrides: &[],
    };
    pub const STRONGHOLD: Self = Structure {
        spawn_overrides: &[],
    };
    pub const SWAMP_HUT: Self = Structure {
        spawn_overrides: &[
            SpawnOverride {
                category: &crate::entity::MobCategory::CREATURE,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[crate::biome::Spawner {
                    r#type: "minecraft:cat",
                    min_count: 1i32,
                    max_count: 1i32,
                    weight: 1i32,
                }],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::MONSTER,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[crate::biome::Spawner {
                    r#type: "minecraft:witch",
                    min_count: 1i32,
                    max_count: 1i32,
                    weight: 1i32,
                }],
            },
        ],
    };
    pub const TRAIL_RUINS: Self = Structure {
        spawn_overrides: &[],
    };
    pub const TRIAL_CHAMBERS: Self = Structure {
        spawn_overrides: &[
            SpawnOverride {
                category: &crate::entity::MobCategory::AMBIENT,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::AXOLOTLS,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::CREATURE,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::MISC,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::MONSTER,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::UNDERGROUND_WATER_CREATURE,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::WATER_AMBIENT,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
            SpawnOverride {
                category: &crate::entity::MobCategory::WATER_CREATURE,
                bounding_box: BoundingBoxType::Piece,
                spawns: &[],
            },
        ],
    };
    pub const VILLAGE_DESERT: Self = Structure {
        spawn_overrides: &[],
    };
    pub const VILLAGE_PLAINS: Self = Structure {
        spawn_overrides: &[],
    };
    pub const VILLAGE_SAVANNA: Self = Structure {
        spawn_overrides: &[],
    };
    pub const VILLAGE_SNOWY: Self = Structure {
        spawn_overrides: &[],
    };
    pub const VILLAGE_TAIGA: Self = Structure {
        spawn_overrides: &[],
    };
    #[must_use]
    pub const fn get(key: &StructureKeys) -> &'static Self {
        match *key {
            StructureKeys::AbandonedCampBambooJungle => &Self::ABANDONED_CAMP_BAMBOO_JUNGLE,
            StructureKeys::AbandonedCampBirchForest => &Self::ABANDONED_CAMP_BIRCH_FOREST,
            StructureKeys::AbandonedCampCherryGrove => &Self::ABANDONED_CAMP_CHERRY_GROVE,
            StructureKeys::AbandonedCampDappledForest => &Self::ABANDONED_CAMP_DAPPLED_FOREST,
            StructureKeys::AbandonedCampFlowerForest => &Self::ABANDONED_CAMP_FLOWER_FOREST,
            StructureKeys::AbandonedCampForest => &Self::ABANDONED_CAMP_FOREST,
            StructureKeys::AbandonedCampMeadow => &Self::ABANDONED_CAMP_MEADOW,
            StructureKeys::AbandonedCampOldGrowthBirchForest => {
                &Self::ABANDONED_CAMP_OLD_GROWTH_BIRCH_FOREST
            }
            StructureKeys::AbandonedCampOldGrowthPineTaiga => {
                &Self::ABANDONED_CAMP_OLD_GROWTH_PINE_TAIGA
            }
            StructureKeys::AbandonedCampOldGrowthSpruceTaiga => {
                &Self::ABANDONED_CAMP_OLD_GROWTH_SPRUCE_TAIGA
            }
            StructureKeys::AbandonedCampPaleGarden => &Self::ABANDONED_CAMP_PALE_GARDEN,
            StructureKeys::AbandonedCampSavanna => &Self::ABANDONED_CAMP_SAVANNA,
            StructureKeys::AbandonedCampSnowyTaiga => &Self::ABANDONED_CAMP_SNOWY_TAIGA,
            StructureKeys::AbandonedCampSparseJungle => &Self::ABANDONED_CAMP_SPARSE_JUNGLE,
            StructureKeys::AbandonedCampSwamp => &Self::ABANDONED_CAMP_SWAMP,
            StructureKeys::AbandonedCampTaiga => &Self::ABANDONED_CAMP_TAIGA,
            StructureKeys::AbandonedCampWindsweptForest => &Self::ABANDONED_CAMP_WINDSWEPT_FOREST,
            StructureKeys::AbandonedCampWoodedBadlands => &Self::ABANDONED_CAMP_WOODED_BADLANDS,
            StructureKeys::AncientCity => &Self::ANCIENT_CITY,
            StructureKeys::BastionRemnant => &Self::BASTION_REMNANT,
            StructureKeys::BuriedTreasure => &Self::BURIED_TREASURE,
            StructureKeys::DesertPyramid => &Self::DESERT_PYRAMID,
            StructureKeys::EndCity => &Self::END_CITY,
            StructureKeys::Fortress => &Self::FORTRESS,
            StructureKeys::Igloo => &Self::IGLOO,
            StructureKeys::JunglePyramid => &Self::JUNGLE_PYRAMID,
            StructureKeys::Mansion => &Self::MANSION,
            StructureKeys::Mineshaft => &Self::MINESHAFT,
            StructureKeys::MineshaftMesa => &Self::MINESHAFT_MESA,
            StructureKeys::Monument => &Self::MONUMENT,
            StructureKeys::NetherFossil => &Self::NETHER_FOSSIL,
            StructureKeys::OceanRuinCold => &Self::OCEAN_RUIN_COLD,
            StructureKeys::OceanRuinWarm => &Self::OCEAN_RUIN_WARM,
            StructureKeys::PillagerOutpost => &Self::PILLAGER_OUTPOST,
            StructureKeys::RuinedPortal => &Self::RUINED_PORTAL,
            StructureKeys::RuinedPortalDesert => &Self::RUINED_PORTAL_DESERT,
            StructureKeys::RuinedPortalJungle => &Self::RUINED_PORTAL_JUNGLE,
            StructureKeys::RuinedPortalMountain => &Self::RUINED_PORTAL_MOUNTAIN,
            StructureKeys::RuinedPortalNether => &Self::RUINED_PORTAL_NETHER,
            StructureKeys::RuinedPortalOcean => &Self::RUINED_PORTAL_OCEAN,
            StructureKeys::RuinedPortalSwamp => &Self::RUINED_PORTAL_SWAMP,
            StructureKeys::Shipwreck => &Self::SHIPWRECK,
            StructureKeys::ShipwreckBeached => &Self::SHIPWRECK_BEACHED,
            StructureKeys::Stronghold => &Self::STRONGHOLD,
            StructureKeys::SwampHut => &Self::SWAMP_HUT,
            StructureKeys::TrailRuins => &Self::TRAIL_RUINS,
            StructureKeys::TrialChambers => &Self::TRIAL_CHAMBERS,
            StructureKeys::VillageDesert => &Self::VILLAGE_DESERT,
            StructureKeys::VillagePlains => &Self::VILLAGE_PLAINS,
            StructureKeys::VillageSavanna => &Self::VILLAGE_SAVANNA,
            StructureKeys::VillageSnowy => &Self::VILLAGE_SNOWY,
            StructureKeys::VillageTaiga => &Self::VILLAGE_TAIGA,
        }
    }
}
