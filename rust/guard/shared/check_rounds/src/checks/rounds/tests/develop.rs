use super::*;
// on disk: the reflog that names this tree's own commits is one the repository in memory does not keep
use l7r_base::testkit::clone_at;

// Where `develop` stands a round is counted in its tip. Would catch the cap lifted by this tree's own page reaching `develop`, and
// held against another session's change of that page.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
#[test]
fn on_develop_another_s_change_of_the_subject_restarts_the_count_and_this_tree_s_own_does_not() {
    let root = clone_at("new-cause-develop");
    let page = root.join("research/questions/0105-x.html");
    std::fs::create_dir_all(page.parent().unwrap()).unwrap();
    std::fs::write(&page, "<p>A.</p>").unwrap();
    commit_all(&root);
    let from = git_out(&root, &["rev-parse", "HEAD"]);
    let said = || {
        git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
        assert_eq!(
            batch_of(Some(&root)),
            git_out(&root, &["rev-parse", "HEAD"])
        );
        let mut s = repeating_state(2, "");
        s["round_batch"] = json!({"quote-check|q:0105": from});
        dispatch(&mut s, &req("n", "quote-check", MANIFEST, Some(&root)))
    };
    std::fs::write(&page, "<p>B.</p>").unwrap();
    commit_all(&root);
    assert!(said().contains("passes its cap of 2"));
    // another's commit, taken in by a move of HEAD that made none here
    std::fs::write(&page, "<p>C.</p>").unwrap();
    git(&root, &["add", "-A"]);
    let who = ["-c", "user.name=u", "-c", "user.email=u@u"];
    let tree = git_out(&root, &["write-tree"]);
    let made = ["commit-tree", &tree, "-p", "HEAD", "-m", "theirs"];
    let theirs = git_out(&root, &[&who[..], &made[..]].concat());
    git(&root, &["reset", "-q", "--hard", &theirs]);
    assert_eq!(said(), "");
}
