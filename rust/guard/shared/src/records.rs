//! THE RUN RECORDS' STORE (feature 462 T595; the GM 2026-11-29: "changing the paths in the code without symlinks is probably
//! actually best ... we can use the existing diagram tooling state repo"). The four append-only record logs - the bypasses, the gate
//! runs, the performance records and the cohort records - were tracked directories under `dev/` (about 10,000 of the repository's
//! 31,652 files); they live in `<git common dir>/l7r-records/<log>/<YYYY-MM>/`, one file a record, the month folders kept as the
//! GM's ruling of 2026-08-24 keeps them. The common directory is the clone's for a pool worktree too, so every tree of a clone and
//! the lane's tree write ONE store and nothing is merged at a landing; `scripts/state-sync.sh` carries it to the private
//! tooling-state repository beside `l7r-events` and `record-checks`. Every reader and writer of the four logs asks this module for
//! the path - never `dev/<log>` - and nothing commits a record any more. The store's documentation is `docs/records/`.

use std::path::{Path, PathBuf};

/// The store's directory under the clone's git common directory.
pub const STORE: &str = "l7r-records";

/// The bypass records: every escape a gate or a `make` recipe honored, refused or saw cancelled (`make audit` lists them).
pub const BYPASS: &str = "bypass-log";
/// The gate runs' records (`make done`, `make quick`, the Rust gate's run-log entries).
pub const RUN: &str = "run-log";
/// The performance records (the call-chain reports a work-budget bundle reads).
pub const PERF: &str = "perf-log";
/// The cohort records `l7r-gate cohort check` reads.
pub const COHORT: &str = "cohort-log";

/// The four logs the store holds, in the order the move and the documentation name them.
pub const LOGS: [&str; 4] = [BYPASS, RUN, PERF, COHORT];

/// The store of the tree at `root`: `<its git common dir>/l7r-records` (a pool worktree's common dir is its clone's).
#[must_use]
pub fn store(root: &Path) -> PathBuf {
    crate::checks::common_dir(root).join(STORE)
}

/// One log's directory in the store of the tree at `root` (`log` is one of [`LOGS`]).
#[must_use]
pub fn log_dir(root: &Path, log: &str) -> PathBuf {
    store(root).join(log)
}

#[cfg(test)]
mod tests {
    use super::{log_dir, store, BYPASS, COHORT, LOGS, PERF, RUN};

    #[test]
    fn a_plain_clone_keeps_its_store_in_its_git_directory() {
        let d = crate::tempdir::TempDir::new("records-clone");
        std::fs::create_dir_all(d.path().join(".git")).unwrap();
        assert_eq!(store(d.path()), d.path().join(".git/l7r-records"));
        assert_eq!(
            log_dir(d.path(), RUN),
            d.path().join(".git/l7r-records/run-log")
        );
        assert_eq!(LOGS, [BYPASS, RUN, PERF, COHORT]);
    }

    #[test]
    fn a_worktree_writes_its_clone_s_store() {
        let d = crate::tempdir::TempDir::new("records-worktree");
        let main = d.path().join("clone/.git");
        std::fs::create_dir_all(main.join("worktrees/w")).unwrap();
        std::fs::write(main.join("worktrees/w/commondir"), "../..\n").unwrap();
        let wt = d.path().join("w");
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}\n", main.join("worktrees/w").display()),
        )
        .unwrap();
        let expected = std::fs::canonicalize(&main)
            .unwrap()
            .join("l7r-records/bypass-log");
        assert_eq!(log_dir(&wt, BYPASS), expected);
    }
}
