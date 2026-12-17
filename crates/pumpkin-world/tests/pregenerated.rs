#![allow(clippy::unwrap_used, clippy::expect_used)]
use pumpkin_config::{chunk::ChunkConfig, world::LevelConfig};
use pumpkin_data::{Block, chunk::ChunkStatus, dimension::Dimension, structures::StructureKeys};
use pumpkin_nbt::{NbtCompound, tag::NbtTag};
use pumpkin_util::math::position::BlockPos;
use pumpkin_world::{
    chunk::{ChunkData, io::Dirtiable},
    chunk_system::{ChunkLoading, ChunkPos, LevelChannel},
    level::{Level, SyncChunk},
};
use std::sync::{Arc, atomic::Ordering};
use std::time::Duration;
use tempfile::TempDir;

fn open(dir: &TempDir) -> Arc<Level> {
    let config = LevelConfig {
        chunk: ChunkConfig::Anvil(Default::default()),
        chunk_io_threads: 1,
        ..LevelConfig::default()
    };
    Level::from_root_folder(&config, dir.path().to_path_buf(), 0, Dimension::OVERWORLD)
}

async fn read(level: &Arc<Level>, pos: ChunkPos) -> Option<SyncChunk> {
    tokio::time::timeout(
        Duration::from_secs(10),
        level.get_or_fetch_chunk(pos, Arc::clone),
    )
    .await
    .expect("chunk waiter must finish even when the slot is missing")
}

#[tokio::test]
async fn only_complete_anvil_chunks_are_published_and_saved() {
    let dir = TempDir::new().unwrap();
    let full = ChunkPos::new(0, 0);
    let partial = ChunkPos::new(1, 0);
    let absent = ChunkPos::new(2, 0);
    let fixture = open(&dir);
    let complete = ChunkData::empty_sync(0, 0);
    let mut piece = NbtCompound::new();
    piece.put("BB", NbtTag::IntArray(vec![1, 23, 4, 8, 29, 11]));
    let mut start = NbtCompound::new();
    start.put_list("Children", vec![NbtTag::Compound(piece)]);
    let mut starts = NbtCompound::new();
    starts.put_compound("minecraft:stronghold", start);
    let mut structures = NbtCompound::new();
    structures.put_compound("starts", starts);
    complete
        .preserved_tags
        .lock()
        .unwrap()
        .put_compound("structures", structures);
    complete.set_block_absolute_y(1, 63, 1, Block::STONE.default_state.id);
    complete.light_populated.store(true, Ordering::Relaxed);
    complete.mark_dirty(true);
    let mut unfinished = ChunkData::empty(1, 0);
    unfinished.status = ChunkStatus::Terrain;
    unfinished.mark_dirty(true);
    fixture
        .write_chunks(vec![(full, complete), (partial, Arc::new(unfinished))])
        .await;
    fixture.shutdown().await;

    let level = open(&dir);
    assert!(level.is_chunk_generated(partial).await);
    let (a, b) = tokio::join!(read(&level, absent), read(&level, absent));
    assert!(a.is_none() && b.is_none());
    assert!(read(&level, partial).await.is_none());
    assert!(!level.is_chunk_loaded(&absent));
    assert!(!level.is_chunk_loaded(&partial));
    let chunk = read(&level, full).await.expect("saved chunk");
    assert_eq!(
        chunk.section.get_block_absolute_y(1, 63, 1),
        Some(Block::STONE.default_state.id)
    );
    chunk.set_block_absolute_y(1, 63, 1, Block::DIRT.default_state.id);
    chunk.mark_dirty(true);
    level.shutdown().await;

    let reopened = open(&dir);
    let locate =
        || reopened.nearest_loaded_structure(BlockPos::new(0, 0, 0), &[StructureKeys::Stronghold]);
    assert_eq!(locate(), None);
    let chunk = read(&reopened, full).await.expect("modified chunk");
    assert_eq!(locate(), Some(BlockPos::new(1, 23, 4)));
    assert_eq!(
        chunk.section.get_block_absolute_y(1, 63, 1),
        Some(Block::DIRT.default_state.id)
    );
    assert!(!reopened.is_chunk_generated(absent).await);
    assert!(reopened.is_chunk_generated(partial).await);
    assert!(read(&reopened, partial).await.is_none());
    reopened.shutdown().await;
}

#[test]
fn view_tickets_have_no_extra_terrain_generation_rings() {
    let mut loading = ChunkLoading::new(Arc::new(LevelChannel::new()));
    let center = ChunkPos::new(0, 0);
    // The Java player adds one ring to its configured view distance.
    let level = ChunkLoading::get_level_from_view_distance(2 + 1);
    loading.add_ticket(center, level);
    assert_eq!(loading.pos_level.len(), 49);
    loading.remove_ticket(center, level);
    assert!(loading.pos_level.is_empty());
    loading.add_force_ticket(center);
    assert_eq!(loading.pos_level.len(), 1);
}

#[test]
fn fixed_window_ignores_force_tickets_and_view_changes() {
    let mut loading = ChunkLoading::fixed_window(Arc::new(LevelChannel::new()));
    let corner = ChunkPos::new(1, -1);
    let far = ChunkPos::new(2, -1);
    loading.remove_ticket(corner, ChunkLoading::FULL_CHUNK_LEVEL);
    loading.add_force_ticket(far);
    loading.add_ticket(far, ChunkLoading::get_level_from_view_distance(3));
    loading.remove_force_ticket(corner);
    loading.send_change();
    assert!(loading.high_priority.is_empty());
    assert_eq!(loading.ticket.len(), 9);
    assert_eq!(loading.pos_level.len(), 9);
    for z in -1..=1 {
        for x in -1..=1 {
            assert_eq!(
                loading.pos_level[&ChunkPos::new(x, z)],
                ChunkLoading::FULL_CHUNK_LEVEL
            );
        }
    }
}

#[tokio::test]
async fn fixed_window_missing_and_decorative_slots_never_wait_forever() {
    let dir = TempDir::new().unwrap();
    let config = LevelConfig {
        fixed_window: true,
        chunk: ChunkConfig::Anvil(Default::default()),
        chunk_io_threads: 1,
        ..LevelConfig::default()
    };
    let level = Level::from_root_folder(&config, dir.path().to_path_buf(), 0, Dimension::OVERWORLD);
    for pos in [
        ChunkPos::new(0, 0),
        ChunkPos::new(-1, 1),
        ChunkPos::new(-2, 2),
        ChunkPos::new(3, 0),
        ChunkPos::new(i32::MIN, 0),
    ] {
        assert!(read(&level, pos).await.is_none());
        assert!(read(&level, pos).await.is_none());
    }
    let outside = ChunkPos::new(2, 0);
    assert!(!level.terrain_allowed(outside));
    assert!(level.terrain_allowed(ChunkPos::new(1, -1)));
    let _ = level.get_entity_chunk(outside).await;
    assert!(level.get_entity_chunk_sync(&outside).is_none());
    assert!(level.loaded_chunks.is_empty());
    level.shutdown().await;
}
