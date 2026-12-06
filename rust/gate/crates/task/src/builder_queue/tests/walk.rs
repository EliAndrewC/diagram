//! RED FIRST (470 T164): `make builder-next` named the ranking's first pick without asking the handout's refusal, so where `make
//! builder-tree` refused it - here the refused base at `develop`'s start - a lower pick it would serve, one starting at `staging`'s
//! tip (`staging_start`, 468 T49), went unnamed. It now walks the ranking as the pool-idle Stop does (470 T160) and names the first
//! pick the handout serves, briefed with the `SCHED_OK` the brief's departure test asks, each piece passed said with its refusal.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::base_refused::{record, DEVELOP, MAIN};

use super::ask;
use crate::builder_tree::tests::{common_of, layout_world};

#[test]
fn over_a_refused_base_builder_next_names_the_pick_starting_at_stagings_tip_below_it() {
    let (_dir, root) = layout_world("queue-walk");
    put(&root, "staged.txt", "staged\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "staged"]);
    let sha = git(&root, &["rev-parse", "--short=10", "HEAD"]);
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("- [ ] T01 open\n- [ ] T02 repairs {sha}\n"),
    );
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T01 fix crates=rust/guard files=-\nT02 fix crates=rust/gate files=-\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tasks"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    // no refusal standing: the ranking's first, as before
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(
        said.contains(
            "\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/guard\" ENTRY=1\n"
        ),
        "{said}"
    );
    assert!(
        !said.contains("passed over, ranked above the pick"),
        "{said}"
    );
    // origin/main refused onto develop: T01 starts at develop and is refused, T02 starts at staging's tip and is named
    let common = common_of(&root);
    let (d, m) = (
        "1111111111111111111111111111111111111111",
        "2222222222222222222222222222222222222222",
    );
    put(&common, DEVELOP, &format!("{d}\n"));
    put(&common, MAIN, &format!("{m}\n"));
    record(&common, d, m, "merge-main: stops in scripts/both.py\n").unwrap();
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(
        said.starts_with("builder-next: 9001 T02, line 2 of specs/9001-x/queue.txt, the scheduling policy's pick"),
        "{said}"
    );
    assert!(
        said.contains("\n  make builder-brief T=T02 F=9001 KIND=fix CRATE=\"rust/gate\" ENTRY=1 SCHED_OK=\"9001 T01 refused by the handout\"\n"),
        "{said}"
    );
    assert!(
        said.contains("  passed over, ranked above the pick - make builder-tree refuses it now: 9001 T01 (its handout starts at develop, and origin/main 2222222222 does not merge onto develop's tip 1111111111)\n"),
        "{said}"
    );
    // every pick refused (T02's line no longer names a commit staging holds): the ranking's first, as before
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 open\n- [ ] T02 open\n",
    );
    git(&root, &["commit", "-qam", "plain"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(
        said.starts_with("builder-next: 9001 T01, line 1 of specs/9001-x/queue.txt"),
        "{said}"
    );
    assert!(!said.contains("SCHED_OK"), "{said}");
}
