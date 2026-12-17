#![allow(clippy::unreachable)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod biome;
pub mod block;
pub mod chunk;
pub mod chunk_system;
pub mod clip;
pub mod cylindrical_chunk_iterator;
pub mod data;
pub mod dimension;
pub mod generation;
pub mod level;
pub mod lighting;
pub mod poi;
pub mod test_instance;
pub mod tick;
pub mod world;
pub mod world_info;

pub use clip::{BlockHitResult, ClipBlock, ClipContext, ClipFluid};

pub const CURRENT_MC_VERSION: &str = pumpkin_data::game_version::NAME;
pub const CURRENT_MC_DATA_VERSION: i32 = pumpkin_data::game_version::WORLD_VERSION;
pub const CURRENT_BEDROCK_MC_VERSION: &str = "1.26.70";
pub const CURRENT_BEDROCK_MC_PROTOCOL: u32 = 2259;

#[macro_export]
macro_rules! global_path {
    ($path:expr) => {{
        use std::path::Path;
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(file!())
            .parent()
            .unwrap()
            .join($path)
    }};
}
