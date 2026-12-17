use super::{ChunkPos, IOLock};
use crate::level::SyncChunk;

use crate::chunk::io::LoadedData::Loaded;
use crate::chunk::io::{Dirtiable, FileIO, LoadedData, run_cpu};
use crate::level::Level;

use pumpkin_data::chunk::ChunkStatus;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use std::time::{Duration, Instant};
use tracing::{debug, error, warn};

pub type RecvChunk = Result<SyncChunk, String>;

/// Rebuilds the stored heightmaps from the blocks. Older builds saved them transposed,
/// and sky light takes `WorldSurface` as the top of each column, so a stale one lets
/// open sky in under roofs.
fn refresh_heightmaps(chunk: &crate::chunk::ChunkData) {
    let rebuilt = chunk.calculate_heightmap();
    let mut stored = chunk
        .heightmap
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if stored.same_columns(&rebuilt, chunk.section.min_y) {
        return;
    }
    *stored = rebuilt;
    drop(stored);
    chunk.mark_dirty(true);
    // The persisted cut height was derived from the stale surface.
    crate::lighting::SkyLightHeightMigration::discard_persisted(chunk);
}

fn process_loaded_chunk(chunk: SyncChunk) -> RecvChunk {
    if chunk.status != ChunkStatus::Full {
        return Err(format!("incomplete status {:?}", chunk.status));
    }
    refresh_heightmaps(&chunk);
    Ok(chunk)
}

pub async fn io_read_work(
    recv: Arc<tokio::sync::Mutex<tokio::sync::mpsc::Receiver<Vec<ChunkPos>>>>,
    send: crossbeam::channel::Sender<(ChunkPos, RecvChunk)>,
    level: Arc<Level>,
    lock: IOLock,
) {
    debug!("io read thread start");

    // Cleaner loop and async recv
    loop {
        let batch = {
            let mut lock_rx = recv.lock().await;
            lock_rx.recv().await
        };
        let Some(batch) = batch else {
            break;
        };
        for pos in &batch {
            // Lock handling
            loop {
                let notified = lock.1.notified();
                if !lock
                    .0
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .contains_key(pos)
                {
                    break;
                }
                notified.await;
            }
        }

        let (t_send, mut t_recv) = tokio::sync::mpsc::channel(1000);

        let mut pending = batch.iter().copied().collect::<super::HashSetType<_>>();
        let level_clone = level.clone();

        let fetch_task = tokio::spawn(async move {
            level_clone
                .chunk_saver
                .fetch_chunks(&level_clone.level_folder, &batch, t_send)
                .await;
        });

        while let Some(data) = t_recv.recv().await {
            let (pos, result) = match data {
                Loaded(chunk) => {
                    let pos = ChunkPos::new(chunk.x, chunk.z);
                    let result = run_cpu(move || process_loaded_chunk(chunk))
                        .await
                        .unwrap_or_else(|err| Err(err.to_string()));
                    (pos, result)
                }
                LoadedData::Missing(pos) => (pos, Err("missing from region".into())),
                LoadedData::Error((pos, err)) => (pos, Err(format!("{err:?}"))),
            };
            if pending.remove(&pos) && send.send((pos, result)).is_err() {
                return;
            }
        }
        // Bad coordinates or an interrupted read must release every waiter.
        for pos in pending {
            let _ = send.send((pos, Err("read returned no matching chunk".into())));
        }
        let _ = fetch_task.await;
    }
    debug!("io read thread stop");
}

/// How often the writer checks for region files with chunks waiting to be written.
const REGION_FLUSH_INTERVAL: Duration = Duration::from_secs(1);

pub async fn io_write_work(
    mut recv: tokio::sync::mpsc::Receiver<Vec<(ChunkPos, SyncChunk)>>,
    level: Arc<Level>,
    lock: IOLock,
) {
    let mut last_flush = Instant::now();
    loop {
        // Don't check cancel_token here (keep saving chunks)
        let received = tokio::time::timeout(REGION_FLUSH_INTERVAL, recv.recv()).await;
        if last_flush.elapsed() >= REGION_FLUSH_INTERVAL {
            level.flush_due_regions().await;
            last_flush = Instant::now();
        }
        let data = match received {
            Ok(Some(data)) => data,
            Ok(None) => break,
            Err(_) => continue,
        };
        // debug!("io write thread receive chunks size {}", data.len());
        let positions = data.iter().map(|(pos, _)| *pos).collect::<Vec<_>>();
        if let Err(e) = level
            .chunk_saver
            .save_chunks(&level.level_folder, data)
            .await
        {
            error!("Failed to save chunks: {:?}", e);
        }

        {
            let mut data = lock
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            for i in positions {
                match data.entry(i) {
                    Entry::Occupied(mut entry) => {
                        let rc = entry.get_mut();
                        if *rc <= 1 {
                            entry.remove();
                        } else {
                            *rc -= 1;
                        }
                    }
                    Entry::Vacant(_) => {
                        warn!(
                            "io_write: attempted to release missing lock entry for {:?}",
                            i
                        );
                    }
                }
            }
        }
        lock.1.notify_waiters();
    }
}
