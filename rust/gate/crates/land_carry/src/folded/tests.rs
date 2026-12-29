// A superseded batch's fix-up folded into the next one: the fold is read from the lane's log, and a kept commit is parked off the
// done refs that a carry spends.

use karo_gate_core::ci::fixtures::{commit, git, put};

use crate::held::repo;

use super::{into, park, KEPT};

#[test]
fn the_fold_is_read_from_the_lane_s_last_line_naming_the_repair() {
    let (_held, dir) = repo("folded-into");
    let common = dir.join(".git");
    assert_eq!(into(&common, "r1"), None);
    put(
        &common,
        "karo-lane/lane.jsonl",
        "{\"event\": \"folded\", \"repair\": \"r2\", \"into\": \"r3\", \"into_batch\": \"lane-3\"}\nnot json\n{\"event\": \"owed\", \"repair\": \"r1\", \"into\": \"r9\"}\n{\"event\": \"folded\", \"repair\": \"r1\", \"into\": \"r4\", \"into_batch\": \"lane-4\"}\n{\"event\": \"folded\", \"repair\": \"r1\"}\n",
    );
    assert_eq!(
        into(&common, "r1"),
        Some(("r4".to_owned(), "lane-4".to_owned()))
    );
    assert_eq!(
        into(&common, "r2"),
        Some(("r3".to_owned(), "lane-3".to_owned()))
    );
    assert_eq!(into(&common, "r5"), None);
}

#[test]
fn a_kept_commit_is_parked_off_its_done_refs_and_one_a_carry_spent_is_left() {
    let (_held, dir) = repo("folded-park");
    commit(&dir, "fix.rs", "fn fix() {}\n");
    let sha = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["update-ref", "refs/karo/done/9001-T01", &sha]);
    git(&dir, &["update-ref", "refs/karo/done/9001-T02", &sha]);
    git(&dir, &["update-ref", "refs/karo/done/9001-T03", "HEAD^"]);
    // the task branch of its handout is moved as a done ref is
    git(&dir, &["update-ref", "refs/heads/task/9001-T01+T02", &sha]);
    let moved = park(&dir, &sha, "lane-1");
    assert_eq!(
        moved,
        [
            "refs/heads/task/9001-T01+T02",
            "refs/karo/done/9001-T01",
            "refs/karo/done/9001-T02"
        ]
    );
    assert_eq!(git(&dir, &["rev-parse", &format!("{KEPT}lane-1")]), sha);
    let left = git(
        &dir,
        &["for-each-ref", "--format=%(refname)", "refs/karo/done/"],
    );
    assert_eq!(left, "refs/karo/done/9001-T03");
    // no ref stands at the commit now, so nothing is moved and nothing is kept anew
    assert!(park(&dir, &sha, "lane-2").is_empty());
    assert_eq!(
        git(&dir, &["for-each-ref", "--format=%(refname)", KEPT]),
        format!("{KEPT}lane-1")
    );
    // a commit git cannot keep under that name: nothing moved
    git(&dir, &["update-ref", "refs/karo/done/9001-T04", &sha]);
    assert!(park(&dir, &sha, "bad..name").is_empty());
    assert!(!git(&dir, &["for-each-ref", "refs/karo/done/9001-T04"]).is_empty());
}
