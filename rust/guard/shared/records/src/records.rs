// THE RUN RECORDS' STORE (feature 462 T595; the GM 2026-11-29: "changing the paths in the code without symlinks is probably
// actually best ... we can use the existing diagram tooling state repo"). The four append-only record logs - the bypasses, the gate
// runs, the performance records and the cohort records - were tracked directories under `dev/` (about 10,000 of the repository's
// 31,652 files); they live in `<git common dir>/l7r-records/<log>/<YYYY-MM>/`, one file a record, the month folders kept as the
// GM's ruling of 2026-08-24 keeps them. The common directory is the clone's for a pool worktree too, so every tree of a clone and
// the lane's tree write ONE store and nothing is merged at a landing; `scripts/state-sync.sh` carries it to the private
// tooling-state repository beside `l7r-events` and `record-checks`. Every reader and writer of the four logs asks this module for
// the path - never `dev/<log>` - and nothing commits a record any more. Feature 484 T12 moved two more logs in the same way: the
// Rust stage gate's records and the idle runs' verdicts.
//
// ONE FILE A RECORD, never one shared file: several sessions append at once, and lines added at the same place of one file conflict
// at every merge, where new files never do. A FOLDER A MONTH, because the bypasses and the gate runs came to about a thousand files a
// week with no end; every reader searches the folders within, so a record written flat before the months still counts.
//
// NO RECORD IS EDITED OR DELETED, to make the history look better or to tidy it: it is the measurement. `make audit` reads the
// bypasses and the gate runs. The gate runs are kept so that how often the full gate runs, and whether a target slowly gets slower,
// can be asked afterwards (the GM 2026-08-24, `docs/gm-rulings/part-3.md`); what a `make done` run adds to its record is said in the
// gate's `measure/runstats.rs`.

use std::path::{Path, PathBuf};

// The store's directory under the clone's git common directory.
pub const STORE: &str = "l7r-records";

// The bypass records: every escape a gate or a `make` recipe honored, refused or saw cancelled (`make audit` lists them), with its
// target, the reason written and the commit. The outcomes: `permitted`, the expensive path ran; `refused`, it was not let; `cancelled`,
// the session read the warning and backed out, which without its own word would look like never having tried. A rising count of
// `cancelled` is the first sign that the cheap path has stopped being enough: the answer is a better cheap path, not more refusals.
pub const BYPASS: &str = "bypass-log";
// The gate runs' records (`make done`, `make quick`, the Rust gate's run-log entries).
pub const RUN: &str = "run-log";
// The performance records (the call-chain reports a work-budget bundle reads).
pub const PERF: &str = "perf-log";
// The cohort records `l7r-gate cohort check` reads.
pub const COHORT: &str = "cohort-log";
// The Rust stage gate's records (2026-10-31 to 11-06; nothing writes one since 444 T39), read by the cohort's `rust_refusal`; moved
// out of the tree's `dev/` by 484 T12.
pub const RUST_GATE: &str = "rust-gate";
// The idle runs' verdicts (`idle_tests_hooks.rs`), moved out of the tree's `dev/` by 484 T12: when, session, commit, target, exit
// code, seconds, suspends and deferrals, the failing checks and the log's path. The next prompt prints the newest once, and the
// session acts on a red: it is a regression found the night it was made.
pub const IDLE: &str = "idle-log";

// The logs the store holds, in the order the move and the documentation name them.
pub const LOGS: [&str; 6] = [BYPASS, RUN, PERF, COHORT, RUST_GATE, IDLE];

// The store of the tree at `root`: `<its git common dir>/l7r-records` (a pool worktree's common dir is its clone's today, the main
// checkout's in the develop branch layout). A `.git` file is read by the layout resolver ([`common_dir`](l7r_base::layout::common_dir),
// 463 T008); a `.git` directory, or none, is `root/.git` as written - a root with no `.git` of its own is never resolved upward, so
// a scratch world inside a checkout never writes that checkout's store.
#[must_use]
pub fn store(root: &Path) -> PathBuf {
    let own = root.join(".git");
    let common = if own.is_file() {
        l7r_base::layout::common_dir(root).unwrap_or(own)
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

    // GUARD_EDIT_OK: feature 476 T08 - step 11 unit R-G6: the beside-the-clone worktree case removed, the checkout's case named so
    // The checkout, its `.git` a directory, keeps the store there (the develop branch layout's `/diagram`).
    #[test]
    fn the_checkout_keeps_its_store_in_its_git_directory() {
        let d = l7r_base::tempdir::TempDir::new("records-checkout");
        std::fs::create_dir_all(d.path().join(".git")).unwrap();
        assert_eq!(store(d.path()), d.path().join(".git/l7r-records"));
        assert_eq!(
            log_dir(d.path(), RUN),
            d.path().join(".git/l7r-records/run-log")
        );
        assert_eq!(LOGS, [BYPASS, RUN, PERF, COHORT, RUST_GATE, IDLE]);
    }

    // 463 T008: in the develop branch layout every tree - the coordinator's, the lane's, a builder's, each
    // `<checkout>/.worktrees/<role>` with a `.git` file - writes the main checkout's one store; a directory with no `.git` of its
    // own is never resolved upward.
    #[test]
    fn every_tree_of_the_new_layout_writes_the_checkout_s_store() {
        let d = l7r_base::tempdir::TempDir::new("records-layout");
        let main = std::fs::canonicalize(d.path()).unwrap().join("diagram");
        let common = main.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let coordinator = l7r_base::builder_pool::Tree {
            tree: main.join(".worktrees/coordinator"),
            feature: String::new(),
            tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        l7r_base::builder_pool::write(&common, &[coordinator]).unwrap();
        assert_eq!(store(&main), common.join(STORE));
        for role in ["coordinator", "land", "b1"] {
            let gd = common.join("worktrees").join(role);
            let tree = main.join(".worktrees").join(role);
            std::fs::create_dir_all(&gd).unwrap();
            std::fs::create_dir_all(&tree).unwrap();
            std::fs::write(gd.join("commondir"), "../..\n").unwrap();
            std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
            let (got, want) = (log_dir(&tree, RUN), common.join("l7r-records/run-log"));
            assert_eq!(got, want, "{role}");
        }
        let stray = main.join(".worktrees/stray");
        std::fs::create_dir_all(&stray).unwrap();
        assert_eq!(store(&stray), stray.join(".git").join(STORE));
    }
}
