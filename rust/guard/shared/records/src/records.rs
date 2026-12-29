// The run records' store: the append-only logs of the bypasses, the gate runs, the performance records, the cohort records, the Rust
// stage gate's records and the idle runs' verdicts. They live in `<git common dir>/karo-records/<log>/`, one file a record. The common
// directory is one for all of a clone's trees, so every tree writes one store and nothing is merged at a landing; `scripts/state-sync.sh`
// carries it to the private tooling-state repository beside `karo-events` and `record-checks`. Every reader and writer in Rust asks this
// module for the path; the gate scripts under `scripts/gates/` that record a bypass spell it themselves, so a change here is made there
// too. No record is committed in this repository.
//
// PROCESS: LOG_ENTRY_IN_ITS_OWN_FILE.one_file_an_entry
// PROCESS: LOG_ENTRY_IN_ITS_OWN_FILE.month_folders
// PROCESS: LOG_ENTRY_IN_ITS_OWN_FILE.one_store
// PROCESS: LOG_ENTRY_IN_ITS_OWN_FILE.never_edited
// One file a record, never one shared file: several sessions append at once, and lines added at the same place of one file conflict at
// every merge, where new files never do. The bypasses and the gate runs stand in a folder a month (`<YYYY-MM>/`), because they come to
// about a thousand files a week with no end; their readers search the folders within, so a record of theirs that stands in no month
// folder still counts. The other logs are flat, and their readers look in no folder.
//
// No record is edited or deleted, to make the history look better or to tidy it: it is the measurement. `make audit` reads the bypasses
// and the gate runs. The gate runs are kept so that how often the full gate runs, and whether a target slowly gets slower, can be asked
// afterward; what a `make done` run adds to its record is said in `rust/gate/crates/measure/src/measure/runstats.rs`.

use std::path::{Path, PathBuf};

// The store's directory under the clone's git common directory.
pub const STORE: &str = "karo-records";

// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// PROCESS: GUARD_ESCAPE_STATES_REASON.record_read_at_close
// The bypass records: some of the escapes that a guard, a gate or a `make` recipe honored, refused or saw cancelled, each with the
// reason written (`make audit` prints the newest). The rest are in the guard log alone, which `make guard-log EVENT=escaped` lists. The
// outcomes of a recipe's record: `permitted`, the expensive path ran; `refused`, it was not let; `cancelled`, the session read the
// warning and backed out, which without its own word would look like never having tried. A rising count of `cancelled` is the first
// sign that the cheap path has stopped being enough: the answer is a better cheap path, not more refusals.
pub const BYPASS: &str = "bypass-log";
// The gate runs' records (`make done`, `make quick`, the Rust gate's run-log entries).
pub const RUN: &str = "run-log";
// The performance records (the call-chain reports a work-budget bundle reads).
pub const PERF: &str = "perf-log";
// The cohort records `karo-gate cohort check` reads.
pub const COHORT: &str = "cohort-log";
// The Rust stage gate's records, read by the cohort's `rust_refusal`. Nothing writes one.
pub const RUST_GATE: &str = "rust-gate";
// PROCESS: IDLE_SESSION_RUNS_TESTS.verdict_told
// The idle runs' verdicts (`idle_tests_hooks.rs`): when, session, commit, target, exit code, seconds, suspends and deferrals, the failing
// checks and the log's path. The next prompt prints the newest once, and the session acts on a red one, which is a regression.
pub const IDLE: &str = "idle-log";

// The logs the store holds.
pub const LOGS: [&str; 6] = [BYPASS, RUN, PERF, COHORT, RUST_GATE, IDLE];

// The store of the tree at `root`: `<its git common dir>/karo-records`. A `.git` file is read by the layout resolver
// ([`common_dir`](karo_text::layout::common_dir)); a `.git` directory, or none, is `root/.git` as written. A root with no `.git` of its
// own is never resolved upward, so a scratch world inside a checkout never writes that checkout's store.
#[must_use]
pub fn store(root: &Path) -> PathBuf {
    let own = root.join(".git");
    let common = if own.is_file() {
        karo_text::layout::common_dir(root).unwrap_or(own)
    } else {
        own
    };
    common.join(STORE)
}

// One log's directory in the store of the tree at `root` (`log` is one of [`LOGS`]).
#[must_use]
pub fn log_dir(root: &Path, log: &str) -> PathBuf {
    store(root).join(log)
}

#[cfg(test)]
mod tests {
    use super::{log_dir, store, BYPASS, COHORT, IDLE, LOGS, PERF, RUN, RUST_GATE, STORE};

    // The checkout, its `.git` a directory, keeps the store there.
    // Asserts LOG_ENTRY_IN_ITS_OWN_FILE.one_store.
    #[test]
    fn the_checkout_keeps_its_store_in_its_git_directory() {
        let d = karo_os::tempdir::TempDir::new("records-checkout");
        std::fs::create_dir_all(d.path().join(".git")).unwrap();
        assert_eq!(store(d.path()), d.path().join(".git/karo-records"));
        assert_eq!(
            log_dir(d.path(), RUN),
            d.path().join(".git/karo-records/run-log")
        );
        assert_eq!(LOGS, [BYPASS, RUN, PERF, COHORT, RUST_GATE, IDLE]);
    }

    // Every tree - the coordinator's, the lane's, a builder's, each `<checkout>/.worktrees/<role>` with a `.git` file - writes the main
    // checkout's one store; a directory with no `.git` of its own is never resolved upward.
    // Asserts LOG_ENTRY_IN_ITS_OWN_FILE.one_store.
    #[test]
    fn every_tree_of_the_new_layout_writes_the_checkout_s_store() {
        let d = karo_os::tempdir::TempDir::new("records-layout");
        let main = std::fs::canonicalize(d.path()).unwrap().join("karo");
        let common = main.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let coordinator = karo_text::builder_pool::Tree {
            tree: main.join(".worktrees/coordinator"),
            feature: String::new(),
            tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        karo_text::builder_pool::write(&common, &[coordinator]).unwrap();
        assert_eq!(store(&main), common.join(STORE));
        for role in ["coordinator", "land", "b1"] {
            let gd = common.join("worktrees").join(role);
            let tree = main.join(".worktrees").join(role);
            std::fs::create_dir_all(&gd).unwrap();
            std::fs::create_dir_all(&tree).unwrap();
            std::fs::write(gd.join("commondir"), "../..\n").unwrap();
            std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
            let (got, want) = (log_dir(&tree, RUN), common.join("karo-records/run-log"));
            assert_eq!(got, want, "{role}");
        }
        let stray = main.join(".worktrees/stray");
        std::fs::create_dir_all(&stray).unwrap();
        assert_eq!(store(&stray), stray.join(".git").join(STORE));
    }
}
