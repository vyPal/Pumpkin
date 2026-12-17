#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub type HashMapType<K, V> = rustc_hash::FxHashMap<K, V>;
pub type HashSetType<K> = rustc_hash::FxHashSet<K>;
pub type ChunkPos = pumpkin_util::math::vector2::Vector2<i32>;
pub type ChunkLevel = HashMapType<ChunkPos, i8>;
pub type IOLock = std::sync::Arc<(
    std::sync::Mutex<HashMapType<ChunkPos, u8>>,
    tokio::sync::Notify,
)>;

pub mod channel;
pub mod chunk_listener;
pub mod chunk_loading;

pub mod schedule;
pub mod worker_logic;

pub use channel::LevelChannel;
pub use chunk_listener::ChunkListener;
pub use chunk_loading::ChunkLoading;

pub use schedule::ChunkSchedule;
