// RED FIRST (470 T160): the pool-idle Stop asked the handout's refusal (470 T157) of the ranking's first pick alone, so where that
// pick was refused - the memory line, the yield to an owed repair, the refused base at `develop`'s start - a lower-ranked pick the
// handout would serve (a measurement on its share, one starting at `staging`'s tip by `staging_start`) was never named and the Stop
// passed. It now walks the ranked work to the first pick `handout::refusal` clears and holds the Stop over it, naming what it passed.
// GUARD_EDIT_OK: feature 470 T160 - the pool-idle Stop walks the ranked work to the first pick the handout serves: its tests

use std::path::Path;

use super::full::memory;
use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};
use crate::shared::base_refused::{record, DEVELOP, MAIN};

// RED FIRST, the memory line: past it the fix ranked first is refused, and the measurement ranked after it takes a warm tree on
// its share (470 T47) - the old code passed the Stop on the fix's refusal.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn past_the_line_a_measurement_ranked_below_a_refused_fix_is_held() {
    let (_dir, clone) = world(
        "walk-share",
        "T3 fix crates=rust/guard files=-\nT4 measurement measures=1 files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    memory(&clone, 6.0);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(
        matches!(&said, Said::Held(i) if i.tasks == "451 T4" && i.pick.measurement),
        "{said:?}"
    );
    let block = refusal(&said).unwrap();
    assert!(
        block.contains("451 T3, ranked above it, the handout refuses (builder-tree refuses every tree: memory in use is 6.00 of 10.00 GiB, past the line of 5.19 GiB).\n"),
        "{block}"
    );
    assert!(
        block.contains("SCHED_OK=\"451 T3 refused by the handout\""),
        "{block}"
    );
    // past the share as well: every pick refused, the first one's refusal said
    memory(&clone, 6.5);
    assert!(
        matches!(judge(&stop("done"), Some(&clone), 3), Said::Refused(why) if why.contains("6.50 of 10.00 GiB")),
    );
}

// `git` in `clone`, its identity set.
fn git(clone: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(clone)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

// RED FIRST, the base: with `origin/main`'s merge onto `develop` refused, the fix ranked first starts at `develop` and is refused,
// and the one after it names a commit `staging` holds and `develop` lacks, so its handout starts at `staging`'s tip
// (`staging_start`, 468 T49) - the old code passed the Stop on the first pick's wait.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn over_a_refused_base_a_pick_starting_at_stagings_tip_ranked_below_is_held() {
    let (_dir, clone) = world(
        "walk-base",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    git(&clone, &["init", "-q", "-b", "staging"]);
    put(&clone.join("staged.txt"), "staged\n");
    git(&clone, &["add", "staged.txt"]);
    git(&clone, &["commit", "-q", "-m", "staged"]);
    let sha = git(&clone, &["rev-parse", "--short=10", "HEAD"]);
    put(
        &clone.join("specs/451-x/tasks.md"),
        &format!("- [ ] T3 open\n- [ ] T4 repairs {}\n", sha.trim()),
    );
    git(&clone, &["add", "specs"]);
    git(&clone, &["commit", "-q", "-m", "tasks"]);
    let common = clone.join(".git");
    let (d, m) = (
        "1111111111111111111111111111111111111111",
        "2222222222222222222222222222222222222222",
    );
    put(&common.join(DEVELOP), &format!("{d}\n"));
    put(&common.join(MAIN), &format!("{m}\n"));
    record(&common, d, m, "merge-main: stops in scripts/both.py\n").unwrap();
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(
        matches!(&said, Said::Held(i) if i.tasks == "451 T4"),
        "{said:?}"
    );
    assert!(
        refusal(&said).is_some_and(|b| b.contains("451 T3, ranked above it, the handout refuses (its handout starts at develop, and origin/main 2222222222 does not merge onto develop's tip 1111111111).")),
        "{said:?}"
    );
}
