//! A tree whose git directory goes between the hand-in's ask and its commit, a rest no file can hold, and a superseded batch's fix-up
//! kept for a carry (lane-74's fix-up r118).

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::{commit, found, rest};
use super::{common_of, held, refs, words};

#[test]
fn a_tree_whose_git_directory_went_commits_nothing_and_stays_held() {
    let (_dir, root, e, b1) = held("done-gone", "T01");
    put(&b1, "scripts/a.py", "x = 2\n");
    let f = found(&words(&["T01", "9001"]), &b1, "9001 T01: the reader", "")
        .ok()
        .unwrap();
    // the checkout the tree stands in, with work of its own the hand-in must never take
    let checkout = common_of(&root).parent().unwrap().to_path_buf();
    let before = git(&checkout, &["rev-parse", "HEAD"]);
    put(&checkout, "stray.txt", "the checkout's own\n");
    std::fs::remove_file(b1.join(".git")).unwrap();
    let said = commit(&f, &e);
    assert_eq!(said.code, 1, "{}", said.stderr);
    // 476 T49: the tree stands inside the checkout, which git names in its place - refused, never staged or committed there
    let want = format!(
        "builder-done: nothing committed in {0}, the tree still held: {0} has no .git of its own - git names ",
        b1.display()
    );
    assert!(said.stderr.starts_with(&want), "{}", said.stderr);
    assert_eq!(refs(&root), "");
    assert_eq!(git(&checkout, &["rev-parse", "HEAD"]), before);
    assert_eq!(git(&checkout, &["status", "--porcelain"]), "?? stray.txt");
    // its rest cannot be written there either: said, with the lines to run
    let sha = "a".repeat(40);
    let rest = rest::write(&b1, &[sha.clone()]);
    let unwritten = rest.contains("not written") && rest.contains(&sha);
    assert!(unwritten, "{rest}");
}

#[test]
fn a_superseded_batch_s_fix_up_is_kept_under_its_tasks_done_refs_for_a_carry() {
    let (_dir, root, _e, b1) = held("done-carry", "T01");
    let f = found(&words(&["T01", "9001"]), &b1, "9001 T01: kept", "")
        .ok()
        .unwrap();
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let kept = f.kept_for_carry(&sha);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let said = kept.stdout.contains(&format!("make carry COMMIT={sha}"));
    assert!(said, "{}", kept.stdout);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
}
