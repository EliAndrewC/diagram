// What a batch's ref holds while it awaits its fix-up, one case a line the wake says (461 T156).

use l7r_gate_core::ci::fixtures::{commit, git as run, repo};
use serde_json::json;

use super::*;

#[test]
fn a_batch_s_ref_is_said_by_what_it_holds_on_the_batch_as_carried() {
    let dir = repo("lane-batch-ref");
    let common = dir.path().join(".git");
    let base = run(&dir, &["rev-parse", "HEAD"]);
    let line = json!({"base": base});
    let at = |sha: &str| {
        run(&dir, &["update-ref", "refs/l7r/batch/lane-1", sha]);
        holds(&common, &line, "lane-1")
    };
    let none = holds(&common, &line, "lane-1");
    let held = none.starts_with("no ref refs/l7r/batch/lane-1 - ");
    assert!(held, "{none}");
    // a line with no base, under a ref it names itself
    let bare = holds(&common, &json!({"ref": "refs/x"}), "lane-1");
    assert!(bare.starts_with("none on refs/x yet - "), "{bare}");
    let still = at(&base);
    let held = still.starts_with("none on refs/l7r/batch/lane-1 yet");
    assert!(held, "{still}");
    commit(&dir, "a", "1");
    let one = run(&dir, &["rev-parse", "HEAD"]);
    let said = at(&one);
    let holds_one = format!("holds {}, ONE commit on the batch as carried", &one[..10]);
    assert!(said.contains(&holds_one), "{said}");
    commit(&dir, "a", "2");
    let two = run(&dir, &["rev-parse", "HEAD"]);
    let said = at(&two);
    let held = said.contains("not taken: 2 commits on the batch as carried");
    assert!(held, "{said}");
    // a merge whose first parent is the side, and a commit of another history
    let tree = format!("{two}^{{tree}}");
    let merge = ["commit-tree", "-m", "m", "-p", &two, "-p", &base, &tree];
    let said = at(&run(&dir, &merge));
    let held = said.contains("not taken: a merge whose first parent is not");
    assert!(held, "{said}");
    let said = at(&run(&dir, &["commit-tree", "-m", "root", &tree]));
    assert!(said.contains("not taken: a commit not built on"), "{said}");
}
