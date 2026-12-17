//! Bounded measurements for the dedicated S31 port. Keep sorting, procfs and
//! terminal I/O off the simulation worker. One sample per completed server tick.
use super::Server;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const WINDOW: usize = 100;
const PHASES: [&str; 9] = [
    "packets",
    "environment",
    "lighting",
    "chunks",
    "players",
    "entities",
    "tracking",
    "block_entities",
    "flush",
];

pub(crate) fn micros(elapsed: Duration) -> u32 {
    u32::try_from(elapsed.as_micros()).unwrap_or(u32::MAX)
}

#[derive(Clone, Copy, Default)]
struct Tick {
    us: u32,
    phases: [u32; PHASES.len()],
}

struct Window {
    ticks: Vec<Tick>,
    next: usize,
    count: u64,
    over_50ms: u64,
    peak: u32,
    pending: Tick,
    explosions: u32,
    last_explosion: [u32; 3],
}

impl Window {
    fn new() -> Self {
        Self {
            ticks: Vec::with_capacity(WINDOW),
            next: 0,
            count: 0,
            over_50ms: 0,
            peak: 0,
            pending: Tick::default(),
            explosions: 0,
            last_explosion: [0; 3],
        }
    }

    fn finish(&mut self, us: u32) {
        self.count += 1;
        self.over_50ms += u64::from(us > 50_000);
        self.peak = self.peak.max(us);
        let mut tick = std::mem::take(&mut self.pending);
        tick.us = us;
        if self.ticks.len() == WINDOW {
            self.ticks[self.next] = tick;
        } else {
            self.ticks.push(tick);
        }
        self.next = (self.next + 1) % WINDOW;
    }

    fn snapshot(&self) -> Snapshot {
        let mut result = Snapshot {
            count: self.count,
            slow: self.over_50ms,
            peak: self.peak,
            explosions: self.explosions,
            last_explosion: self.last_explosion,
            ..Snapshot::default()
        };
        for tick in &self.ticks {
            result.times.push(tick.us);
            if tick.us >= result.worst.us {
                result.worst = *tick;
            }
            for (sum, us) in result.sums.iter_mut().zip(tick.phases) {
                *sum += u64::from(us);
            }
        }
        result
    }
}

#[derive(Default)]
struct Snapshot {
    times: Vec<u32>,
    count: u64,
    slow: u64,
    peak: u32,
    sums: [u64; PHASES.len()],
    worst: Tick,
    explosions: u32,
    last_explosion: [u32; 3],
}

impl Snapshot {
    // Median averages the middle pair. Tail percentiles use nearest rank.
    fn distribution(&mut self) -> [u32; 5] {
        let n = self.times.len();
        if n == 0 {
            return [0; 5];
        }
        self.times.sort_unstable();
        let rank = |p: usize| self.times[(p * n).div_ceil(100) - 1];
        let avg = self.times.iter().copied().map(u64::from).sum::<u64>() / n as u64;
        [
            avg as u32,
            u32::midpoint(self.times[(n - 1) / 2], self.times[n / 2]),
            rank(95),
            rank(99),
            rank(100),
        ]
    }
}

pub(crate) struct Monitor {
    start: Instant,
    window: Mutex<Window>,
}

impl Monitor {
    pub(crate) fn new() -> Self {
        Self {
            start: Instant::now(),
            window: Mutex::new(Window::new()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Window> {
        self.window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn world(&self, durations: [Duration; 8]) {
        let mut w = self.lock();
        for (sum, elapsed) in w.pending.phases.iter_mut().zip(durations) {
            *sum = sum.saturating_add(micros(elapsed));
        }
    }

    pub(crate) fn flush(&self, elapsed: Duration) {
        self.lock().pending.phases[8] = micros(elapsed);
    }

    pub(crate) fn explosion(&self, durations: [Duration; 3]) {
        let mut w = self.lock();
        w.explosions = w.explosions.saturating_add(1);
        w.last_explosion = durations.map(micros);
    }

    pub(crate) fn finish(&self, ns: i64) {
        self.lock()
            .finish(micros(Duration::from_nanos(ns.max(0) as u64)));
    }

    pub(crate) fn report(&self, server: &Server, console: bool) -> String {
        let mut s = self.lock().snapshot();
        let n = s.times.len();
        let [avg, median, p95, p99, max] = s.distribution();
        let (mut players, mut entities, mut loaded, mut active) = (0, 0, 0, 0);
        for world in server.worlds.load().iter() {
            players += world.players.load().len();
            entities += world.entities.load().len();
            loaded += world.level.loaded_chunk_count();
            active += world
                .active_chunks
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .len();
        }
        let mut out = String::with_capacity(1024);
        let [rays, damage, blocks] = s.last_explosion;
        if console {
            let _ = writeln!(
                out,
                "S31 | {players} players | {entities} entities | {loaded} loaded chunks | {active} active"
            );
            let _ = writeln!(
                out,
                "MSPT ({n} ticks) avg {:.3} median {:.3} p95 {:.3} p99 {:.3} max {:.3}",
                avg as f64 / 1000.,
                median as f64 / 1000.,
                p95 as f64 / 1000.,
                p99 as f64 / 1000.,
                max as f64 / 1000.
            );
            let _ = writeln!(
                out,
                "Since start | {} ticks | {} over 50 ms | peak {} us",
                s.count, s.slow, s.peak
            );
            out.push_str("Phases in us (mean/slowest tick)");
        } else {
            let _ = write!(
                out,
                "S31STAT ms={} ticks={} n={n} avg_us={avg} median_us={median} p95_us={p95} p99_us={p99} max_us={max} slow={} peak_us={} players={players} entities={entities} loaded={loaded} active={active}",
                self.start.elapsed().as_millis(),
                s.count,
                s.slow,
                s.peak
            );
        }
        for (i, phase) in PHASES.iter().enumerate() {
            let mean = s.sums[i] / n.max(1) as u64;
            let worst = s.worst.phases[i];
            if console {
                let _ = write!(out, " {phase}={mean}/{worst}");
            } else {
                let _ = write!(out, " {phase}_us={mean} worst_{phase}_us={worst}");
            }
        }
        if console {
            out.push('\n');
        }
        let _ = write!(
            out,
            " explosions={} rays_us={rays} damage_us={damage} blocks_us={blocks}",
            s.explosions
        );
        if console {
            out.push_str("\nMemory (KiB) and faults");
        }
        for (file, keys) in [
            (
                "/proc/self/status",
                &[
                    ("VmRSS:", "rss"),
                    ("VmHWM:", "hwm"),
                    ("RssAnon:", "anon"),
                    ("Threads:", "threads"),
                ][..],
            ),
            (
                "/proc/meminfo",
                &[
                    ("MemAvailable:", "avail"),
                    ("SwapTotal:", "swap_total"),
                    ("SwapFree:", "swap_free"),
                ][..],
            ),
        ] {
            if let Ok(data) = std::fs::read_to_string(file) {
                for line in data.lines() {
                    let mut fields = line.split_ascii_whitespace();
                    if let Some(key) = fields.next()
                        && let Some((_, name)) = keys.iter().find(|(k, _)| *k == key)
                        && let Some(value) = fields.next()
                    {
                        let _ = write!(out, " {name}={value}");
                    }
                }
            }
        }
        if let Ok(data) = std::fs::read_to_string("/proc/self/stat")
            && let Some((_, cols)) = data.rsplit_once(')')
            && let Some(major) = cols.split_ascii_whitespace().nth(9)
        {
            let _ = write!(out, " major={major}");
        }
        if console {
            out.push_str("\nNOR since boot");
        }
        if let Ok(data) = std::fs::read_to_string("/proc/s31_flash") {
            let _ = write!(out, " {}", data.trim());
        } else if console {
            out.push_str(" unavailable");
        }
        if !console {
            out.push_str(" S31END");
        }
        out
    }
}

/// Opt-in. Use the existing blocking pool so UART backpressure and procfs reads
/// don't run on the simulation worker or block the single async I/O worker.
pub(crate) fn start(server: &Arc<Server>) {
    if std::env::var("S31_RECORD").as_deref() != Ok("1") {
        return;
    }
    let weak = Arc::downgrade(server);
    let stop = server.stop_token.clone();
    server.spawn_task(async move {
        loop {
            tokio::select! {
                () = stop.cancelled() => break,
                () = tokio::time::sleep(Duration::from_secs(3)) => {}
            }
            let Some(server) = weak.upgrade() else { break };
            if tokio::task::spawn_blocking(move || {
                let line = server.s31.report(&server, false);
                use std::io::Write as _;
                let _ = writeln!(std::io::stderr().lock(), "{line}");
            })
            .await
            .is_err()
            {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distribution_uses_completed_ticks_and_correct_ranks() {
        let mut w = Window::new();
        assert_eq!(w.snapshot().distribution(), [0; 5]);
        w.finish(50_000);
        assert_eq!(w.snapshot().distribution(), [50_000; 5]);
        w.finish(50_100);
        assert_eq!(
            w.snapshot().distribution(),
            [50_050, 50_050, 50_100, 50_100, 50_100]
        );
        for i in (1..=100).rev() {
            w.pending.phases[3] = i;
            w.finish(i * 10);
        }
        let mut s = w.snapshot();
        assert_eq!(s.distribution(), [505, 505, 950, 990, 1000]);
        assert_eq!((s.count, s.slow, s.peak), (102, 1, 50_100));
        assert_eq!(s.worst.phases[3], 100);
        assert_eq!(s.sums[3], 5050);
    }

    #[test]
    fn phases_reset_and_explosions_survive_window() {
        let m = Monitor::new();
        m.world([Duration::from_micros(10); 8]);
        m.flush(Duration::from_micros(20));
        m.explosion([Duration::from_millis(5); 3]);
        m.finish(100_000);
        m.finish(200_000);
        let s = m.lock().snapshot();
        assert_eq!(s.worst.phases, [0; 9]);
        assert_eq!(s.sums[8], 20);
        assert_eq!(s.last_explosion, [5000; 3]);
        assert_eq!(s.explosions, 1);
    }
}
