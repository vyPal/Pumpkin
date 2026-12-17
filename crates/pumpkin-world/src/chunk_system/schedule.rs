use super::worker_logic::{RecvChunk, io_read_work, io_write_work};
use super::{
    ChunkLevel, ChunkListener, ChunkLoading, ChunkPos, HashMapType, HashSetType, IOLock,
    LevelChannel,
};
use crate::chunk::io::Dirtiable;
use crate::level::{Level, LoadedChunkChange, SyncChunk};
use dashmap::DashMap;
use pumpkin_config::lighting::LightingEngineConfig;
use pumpkin_util::math::vector2::Vector2;
use rustc_hash::FxBuildHasher;

use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tracing::{error, info, warn};

/// Only full chunks on disk have work to schedule. Keep the ticket
/// priorities, I/O workers, publication and save hooks without a terrain DAG.
pub struct ChunkSchedule {
    last_level: ChunkLevel,
    last_high_priority: Vec<ChunkPos>,
    send_level: Arc<LevelChannel>,

    public_chunk_map: Arc<DashMap<Vector2<i32>, SyncChunk, FxBuildHasher>>,
    loaded_chunk_changes: Arc<crossbeam::queue::SegQueue<LoadedChunkChange>>,
    pending: HashSetType<ChunkPos>,
    failed: HashSetType<ChunkPos>,
    io_lock: IOLock,
    recv_chunk: crossbeam::channel::Receiver<(ChunkPos, RecvChunk)>,
    io_read: tokio::sync::mpsc::Sender<Vec<ChunkPos>>,
    io_write: tokio::sync::mpsc::Sender<Vec<(ChunkPos, SyncChunk)>>,
    listener: Arc<ChunkListener>,
    lighting_config: LightingEngineConfig,
}

impl ChunkSchedule {
    fn publish_chunk(&self, pos: ChunkPos, chunk: SyncChunk) -> Option<SyncChunk> {
        let previous = self.public_chunk_map.insert(pos, chunk);
        if previous.is_none() {
            self.loaded_chunk_changes
                .push(LoadedChunkChange::Loaded(pos));
        }
        previous
    }

    fn unpublish_chunk(&self, pos: ChunkPos) -> Option<SyncChunk> {
        let removed = self.public_chunk_map.remove(&pos).map(|(_, chunk)| chunk);
        if removed.is_some() {
            self.loaded_chunk_changes
                .push(LoadedChunkChange::Unloaded(pos));
        }
        removed
    }

    pub fn create(
        io_read_thread_count: usize,
        level: Arc<Level>,
        level_channel: Arc<LevelChannel>,
        listener: Arc<ChunkListener>,
        thread_tracker: &mut Vec<thread::JoinHandle<()>>,
    ) {
        let (send_chunk, recv_chunk) = crossbeam::channel::unbounded();

        let (send_read_io, recv_read_io) = tokio::sync::mpsc::channel(io_read_thread_count + 5);
        let recv_read_io = Arc::new(tokio::sync::Mutex::new(recv_read_io));

        let (send_write_io, recv_write_io) = tokio::sync::mpsc::channel(500);

        let io_lock = Arc::new((
            Mutex::new(HashMapType::default()),
            tokio::sync::Notify::new(),
        ));

        for _ in 0..io_read_thread_count {
            level.chunk_system_tasks.spawn(io_read_work(
                recv_read_io.clone(),
                send_chunk.clone(),
                level.clone(),
                io_lock.clone(),
            ));
        }

        level.chunk_system_tasks.spawn(io_write_work(
            recv_write_io,
            level.clone(),
            io_lock.clone(),
        ));

        let level_sched = level;
        let lighting_config = level_sched.lighting_config;
        let handle = thread::Builder::new()
            .name("Schedule".to_string())
            .spawn(move || {
                let scheduler = Self {
                    last_level: ChunkLevel::default(),
                    last_high_priority: Vec::new(),
                    send_level: level_channel,
                    public_chunk_map: level_sched.loaded_chunks.clone(),
                    loaded_chunk_changes: level_sched.loaded_chunk_changes.clone(),
                    pending: HashSetType::default(),
                    failed: HashSetType::default(),
                    io_lock,
                    recv_chunk,
                    io_read: send_read_io,
                    io_write: send_write_io,
                    listener,
                    lighting_config,
                };
                scheduler.work(&level_sched);
            })
            .expect("Failed to spawn Scheduler Thread");

        thread_tracker.push(handle);
    }

    fn apply_lighting_override(&self, chunk: &SyncChunk) {
        match self.lighting_config {
            LightingEngineConfig::Full => {
                let mut engine = chunk
                    .light_engine
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                for section in &mut engine.block_light {
                    section.fill(15);
                }
                for section in &mut engine.sky_light {
                    section.fill(15);
                }
                chunk.dirty.store(true, Relaxed);
            }
            LightingEngineConfig::Dark => {
                let mut engine = chunk
                    .light_engine
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                for section in &mut engine.block_light {
                    section.fill(0);
                }
                for section in &mut engine.sky_light {
                    section.fill(0);
                }
                chunk.dirty.store(true, Relaxed);
            }
            LightingEngineConfig::Default => {}
        }
    }

    fn save(&self, level: &Level, unload: bool) {
        let hook = level.chunk_save_hook();
        // Hooks can read other chunks. Do not hold a DashMap guard across a hook.
        let positions: Vec<_> = self
            .public_chunk_map
            .iter()
            .map(|entry| *entry.key())
            .filter(|pos| !unload || !self.last_level.contains_key(pos))
            .collect();
        let mut chunks = Vec::new();
        for pos in positions {
            let chunk = if unload {
                self.unpublish_chunk(pos)
            } else {
                self.public_chunk_map.get(&pos).map(|c| c.clone())
            };
            let Some(chunk) = chunk else { continue };
            if let Some(hook) = &hook {
                hook.before_chunk_save(&chunk, unload);
            }
            if chunk.is_dirty() {
                chunks.push((pos, chunk));
            }
        }
        if chunks.is_empty() {
            return;
        }
        let mut lock = self.io_lock.0.lock().unwrap();
        for (pos, _) in &chunks {
            *lock.entry(*pos).or_insert(0) += 1;
        }
        drop(lock);
        if self.io_write.blocking_send(chunks).is_err() {
            error!("Chunk writer exited before save");
        }
    }

    fn receive_chunk(&mut self, pos: ChunkPos, result: RecvChunk) {
        self.pending.remove(&pos);
        if !self.last_level.contains_key(&pos) {
            return;
        }
        match result {
            Ok(chunk) => {
                self.apply_lighting_override(&chunk);
                self.publish_chunk(pos, chunk.clone());
                self.listener.process_new_chunk(pos, &chunk);
            }
            Err(reason) => {
                warn!(
                    "Pre-generated chunk ({}, {}) unavailable: {reason}",
                    pos.x, pos.y
                );
                self.failed.insert(pos);
                self.listener.fail(pos);
            }
        }
    }

    fn work(mut self, level: &Arc<Level>) {
        loop {
            if level.shut_down_chunk_system.load(Relaxed) {
                info!("Saving chunks before shutdown...");
                self.save(level, false);
                break;
            }
            if level.should_save.swap(false, Relaxed) {
                self.save(level, false);
            }
            if level.should_unload.swap(false, Relaxed) {
                self.save(level, true);
            }
            let (changes, priority) = if self.pending.is_empty() {
                self.send_level.wait_and_get(level)
            } else {
                self.send_level.get()
            };
            if let Some(pri) = priority {
                self.last_high_priority = pri;
            }
            if let Some(levels) = changes {
                for (pos, value) in levels {
                    if value <= ChunkLoading::FULL_CHUNK_LEVEL {
                        self.last_level.insert(pos, value);
                    } else {
                        self.last_level.remove(&pos);
                        self.failed.remove(&pos);
                        self.listener.forget(pos);
                    }
                }
            }
            let mut batch: Vec<_> = self
                .last_level
                .keys()
                .copied()
                .filter(|p| {
                    !self.pending.contains(p)
                        && !self.failed.contains(p)
                        && !self.public_chunk_map.contains_key(p)
                })
                .collect();
            batch.sort_unstable_by_key(|p| {
                (
                    !self.last_high_priority.contains(p),
                    self.last_level[p],
                    p.x,
                    p.y,
                )
            });
            if !batch.is_empty() {
                self.pending.extend(batch.iter().copied());
                if self.io_read.blocking_send(batch).is_err() {
                    break;
                }
            }
            if !self.pending.is_empty() {
                match self.recv_chunk.recv_timeout(Duration::from_millis(10)) {
                    Ok((pos, result)) => self.receive_chunk(pos, result),
                    Err(crossbeam::channel::RecvTimeoutError::Disconnected) => break,
                    Err(crossbeam::channel::RecvTimeoutError::Timeout) => (),
                }
                while let Ok((pos, result)) = self.recv_chunk.try_recv() {
                    self.receive_chunk(pos, result);
                }
            }
        }
    }
}
