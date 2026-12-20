// THE CONTAINER'S PROCESS SLOTS (feature 463 T108): the cgroup's `pids.current` against its `pids.max`, and the command names
// holding the most tasks. At 2026-12-01 17:24Z the container reached its `pids.max` of 2,048 (`pids.events` max=317): five hook
// suites failed to fork (EAGAIN) and an unbounded backup push then deadlocked the correctness tier for 77 minutes; nothing
// recorded the count, so what filled it was unknown. The clone's sampler records both each sample (`pids`, `pid_top`), steps the
// builder count down past [`DOWN_FRAC`] (the measure crate's `sampler/adjust.rs`), and `make builder-tree` refuses a new tree past
// [`REFUSE_FRAC`] (the task crate's `builder_tree/pids.rs`). `docs/process/audits/builder-count-auto.md` holds both knobs.
//
// A TASK IS A THREAD: `pids.current` counts every thread of the cgroup, so the names are ranked by their threads (`Threads:` of
// each process's `status`, one where it gives none), their processes beside them.
// GUARD_EDIT_OK: feature 463 T108 - adding an operation, the process slots the sampler records and the handout reads

use std::path::Path;

// PROCESS: GUESS
// The share of `pids.max` past which the builder count steps down one, at once. GUESS, measured (499 T09,
// `docs/records/measurements/2026-12-20/499-t09-pids-line/results.md`): at the 2,048 limit, 1,433 - one largest rise between two
// samples (548 over 44,408 samples, 12-15 to 12-20) still fits under the limit, and no sample of the full load (peak 1,261) passed
// it; 0.5 (463 T108) stepped 6 -> 5 three times on 12-20 for `bash`/`git` bursts gone in 20 to 40 s.
pub const DOWN_FRAC: f64 = 0.7;
// The share of `pids.max` past which a new tree is not handed out. GUESS (463 T108): at the 2,048 limit, 1,536 - one more
// builder's suite fan-out (about 500 tasks) still fits under the limit before a fork fails.
pub const REFUSE_FRAC: f64 = 0.75;
// The names a sample keeps. GUESS: enough to name what filled the slots, short enough to keep a sample a line.
pub const TOP: usize = 5;

// The process slots: `pids.current`, and `pids.max` where it is a number (none where `max`, no limit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slots {
    pub current: u64,
    pub max: Option<u64>,
}

impl Slots {
    // The line at `frac` of the limit, tasks; none where there is no limit.
    #[must_use]
    pub fn line(&self, frac: f64) -> Option<u64> {
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a task limit is far under 2^52 and the share positive"
        )]
        self.max.map(|m| (m as f64 * frac) as u64)
    }

    // Whether the count is past `frac` of the limit (no limit: never).
    #[must_use]
    pub fn over(&self, frac: f64) -> bool {
        self.line(frac).is_some_and(|l| self.current > l)
    }
}

// The slots read from the cgroup directory `cgroup`; none where it has no `pids.current` (no pids controller).
#[must_use]
pub fn read(cgroup: &Path) -> Option<Slots> {
    let num = |name: &str| {
        std::fs::read_to_string(cgroup.join(name))
            .ok()?
            .trim()
            .parse::<u64>()
            .ok()
    };
    Some(Slots {
        current: num("pids.current")?,
        max: num("pids.max"),
    })
}

// One command name's share of the slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub comm: String,
    pub procs: u64,
    pub threads: u64,
}

// The `n` command names under `proc` holding the most threads, most first (ties: more processes, then by name).
#[must_use]
pub fn top(proc: &Path, n: usize) -> Vec<Name> {
    let mut names: std::collections::BTreeMap<String, (u64, u64)> =
        std::collections::BTreeMap::new();
    for e in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        if !e
            .file_name()
            .to_string_lossy()
            .bytes()
            .all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let dir = e.path();
        let comm = std::fs::read_to_string(dir.join("comm")).unwrap_or_default();
        let comm = comm.trim();
        if comm.is_empty() {
            continue;
        }
        let threads = std::fs::read_to_string(dir.join("status"))
            .unwrap_or_default()
            .lines()
            .find_map(|l| l.strip_prefix("Threads:")?.trim().parse().ok())
            .unwrap_or(1);
        let entry = names.entry(comm.to_owned()).or_default();
        entry.0 += 1;
        entry.1 += threads;
    }
    let mut all: Vec<Name> = names
        .into_iter()
        .map(|(comm, (procs, threads))| Name {
            comm,
            procs,
            threads,
        })
        .collect();
    all.sort_by(|a, b| b.threads.cmp(&a.threads).then(b.procs.cmp(&a.procs)));
    all.truncate(n);
    all
}

// The names as one phrase: `node 40 threads in 1, rustc 4 threads in 2`.
#[must_use]
pub fn said(names: &[Name]) -> String {
    names
        .iter()
        .map(|n| format!("{} {} threads in {}", n.comm, n.threads, n.procs))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::{read, said, top, Name, Slots};
    use crate::tempdir::TempDir;

    fn put(path: &std::path::Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn the_slots_and_their_lines_are_read_and_no_limit_is_never_over() {
        let t = TempDir::new("pids");
        let cg = t.path();
        assert_eq!(read(cg), None);
        put(&cg.join("pids.current"), "1100\n");
        put(&cg.join("pids.max"), "max\n");
        let free = read(cg).unwrap();
        assert_eq!(
            free,
            Slots {
                current: 1100,
                max: None
            }
        );
        assert!(!free.over(0.1));
        put(&cg.join("pids.max"), "2048\n");
        let s = read(cg).unwrap();
        assert_eq!(
            (s.line(0.5), s.over(0.5), s.over(0.75)),
            (Some(1024), true, false)
        );
    }

    #[test]
    fn the_names_are_ranked_by_threads_and_said_in_one_phrase() {
        let t = TempDir::new("pids-top");
        let proc = t.path();
        put(&proc.join("1/comm"), "bash\n");
        put(&proc.join("2/comm"), "bash\n");
        put(&proc.join("3/comm"), "node\n");
        put(&proc.join("3/status"), "Name:\tnode\nThreads:\t9\n");
        put(&proc.join("4/comm"), "\n");
        put(&proc.join("self/comm"), "bash\n");
        let got = top(proc, 2);
        assert_eq!(
            got,
            [
                Name {
                    comm: "node".to_owned(),
                    procs: 1,
                    threads: 9
                },
                Name {
                    comm: "bash".to_owned(),
                    procs: 2,
                    threads: 2
                }
            ]
        );
        assert_eq!(said(&got), "node 9 threads in 1, bash 2 threads in 2");
    }
}
