// ROOM FOR THE MODEL: a server loads it only where the container's memory cap leaves room, and waits, saying so, where it does not. WHY:
// memguard, the host's guard on that cap, killed the server 15 times from 2026-12-22 to 24; each kill ended a search, and the next search
// loaded the model afresh into the same full container.
//
// The figure is what the processes and the kernel hold, less what the kernel's slab gives back, as a builder's start reads it
// (`rust/gate/crates/memory/src/mem_limit.rs`, `start_room`; repeated here because this crate is built from its own sources alone). It is
// NOT `memory.current` less the inactive cache, as the landing's cohort reads it (`rust/gate/crates/land_run/src/memory.rs`): the
// container's file cache fills whatever is left, so that figure said 0.7 to 2.5 GiB free where 6.2 were (2026-12-26), and a search would
// seldom start.
//
// The cap is the lower of the container's own and the one the sampler writes beside the build slots, which the host may lower. What cannot
// be read refuses nothing. The wait has no end, as a place's has none: a model loaded for want of patience is the one memguard kills.
// Room at the load is no promise of room later: a compile that starts beside a loaded model can still fill the cap.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::places::Wait;

// What a loaded model holds at its most, MiB: 1.34 GB for a batch of eight, taken as GiB.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_room
const MODEL_MIB: u64 = 1372;
// What is to stay free under the cap once it is loaded, MiB: memguard's kills came from 8.0 of 10 GB in use up.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_room
const CLEAR_MIB: u64 = 2048;
// The percent of the last minute with every process stalled on memory past which none is loaded, as a builder's start has it.
// PROCESS: GUESS
const STALL_PCT: f64 = 10.0;
// How long the sampler's limit is held to after it was written, as `mem_limit.rs` has it.
// PROCESS: GUESS
const FRESH: Duration = Duration::from_secs(60);

// The variable naming the cgroup asked, which [`crate::relay::command`] sets; a server started with none asks for no room.
pub const CGROUP: &str = "L7R_EMBED_CGROUP";

// Where the figures are read: the container's cgroup, and the sampler's limit.
pub struct Room {
    pub cgroup: PathBuf,
    pub limit: PathBuf,
}

impl Room {
    // The files the environment names; none where it names no cgroup.
    #[must_use]
    pub fn of(var: &dyn Fn(&str) -> String) -> Option<Self> {
        let cgroup = var(CGROUP);
        (!cgroup.is_empty()).then(|| Self {
            cgroup: cgroup.into(),
            limit: Path::new(&var("HOME")).join(".cache/l7r-build-slots/mem-limit"),
        })
    }

    // The cap, bytes; none where there is none, or none that reads.
    fn cap(&self) -> Option<u64> {
        let number = |at: &Path| std::fs::read_to_string(at).ok()?.trim().parse().ok();
        let written = std::fs::metadata(&self.limit).and_then(|m| m.modified());
        let fresh = written.is_ok_and(|at| {
            let age = SystemTime::now().duration_since(at);
            age.unwrap_or_default() <= FRESH
        });
        let lowered = fresh.then(|| number(&self.limit)).flatten();
        let own = number(&self.cgroup.join("memory.max"));
        own.into_iter().chain(lowered).min()
    }

    // Why the model has no room now; none where it has.
    #[must_use]
    pub fn short(&self) -> Option<String> {
        let read = |name: &str| std::fs::read_to_string(self.cgroup.join(name)).unwrap_or_default();
        let pressure = read("memory.pressure");
        let full = pressure.lines().find(|l| l.starts_with("full "));
        let stalled = full
            .and_then(|l| l.split(' ').find_map(|w| w.strip_prefix("avg60=")))
            .and_then(|n| n.parse::<f64>().ok())
            .filter(|pct| *pct > STALL_PCT);
        if let Some(pct) = stalled {
            return Some(format!(
                "every process stood waiting for memory {pct}% of the last minute, and it loads at {STALL_PCT}% or less"
            ));
        }
        let stat = read("memory.stat");
        let held = |key: &str| {
            let line = |l: &str| l.strip_prefix(key)?.strip_prefix(' ')?.parse::<u64>().ok();
            stat.lines().find_map(line).unwrap_or(0)
        };
        let used = held("anon") + held("shmem") + held("kernel");
        let used = used.saturating_sub(held("slab_reclaimable"));
        let free = self.cap()?.saturating_sub(used) >> 20;
        let need = MODEL_MIB + CLEAR_MIB;
        (free < need)
            .then(|| format!("{free} MiB are free under the memory cap, and it asks {need}"))
    }
}

// Waits, as `wait` says, until `room` has room for the model.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_room
pub fn wait_for(room: &Room, wait: &Wait) {
    let mut said: Option<Instant> = None;
    while let Some(why) = room.short() {
        if said.is_none_or(|at| at.elapsed() >= wait.notice) {
            (wait.say)(&format!(
                "l7r-embed: waiting for memory to load the search model: {why}; the search goes on by itself once there is room"
            ));
            said = Some(Instant::now());
        }
        std::thread::sleep(wait.poll);
    }
}

#[cfg(test)]
mod tests;
