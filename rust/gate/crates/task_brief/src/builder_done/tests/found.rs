// The hand-in's door in (moved out of `tests.rs` with `found.rs`, 463 T101): the tree found, its commit made elsewhere kept as a
// hand-in (461 T07), and the kind its builder was briefed as (461 T44).

use super::*;

// 461 T07: the hand-in's door in - the tree found as `make builder-done` finds it, its refusals asked, and a commit made elsewhere
// than the tree's HEAD kept under the done ref with `"handed_in": true` on its `done` line, the tree released.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one hand-in's whole path, refusals to release, in order"
)]
fn a_found_tree_s_commit_made_elsewhere_is_kept_as_a_hand_in() {
    let (_dir, root, _e, b1) = held("done-found", "T01");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let refusal = super::super::found(&words(&["T01"]), &root, "m", "")
        .err()
        .unwrap();
    assert!(refusal.stderr.contains("F=<feature>"));
    let f = super::super::found(
        &words(&["T01", "9001"]),
        &root,
        " the subject ",
        "the reason given",
    )
    .unwrap();
    assert_eq!(
        (f.tree(), f.clone_head(), f.feature()),
        (b1.as_path(), head.as_str(), "9001")
    );
    assert_eq!(f.tasks(), ["T01".to_owned()]);
    assert_eq!(
        f.command(),
        "make builder-done T=T01 F=9001 MSG='the subject'"
    );
    assert_eq!(
        f.message(),
        format!(
            "the subject\nGUARD_EDIT_OK: the reason given\n\n{}\n",
            super::super::trailer()
        )
    );
    // MSG's body after a blank line, the Decisions list (461 T171), kept between the subject and the guard line
    let listed = super::super::found(
        &words(&["T01", "9001"]),
        &root,
        "the subject\n\nDecisions:\n- one: its why\n",
        "",
    )
    .unwrap();
    assert_eq!(
        listed.message(),
        format!(
            "the subject\n\nDecisions:\n- one: its why\n\n{}\n",
            super::super::trailer()
        )
    );
    // 461 T176: a re-run carries MSG whole - the subject, a blank line and the body - so the Decisions list is not lost
    assert_eq!(
        listed.command(),
        "make builder-done T=T01 F=9001 MSG='the subject\n\nDecisions:\n- one: its why'"
    );
    assert_eq!(
        listed.script_command(Path::new("/g.sh"), false),
        format!(
            "cd {} && MSG='the subject\n\nDecisions:\n- one: its why' GUARD='' /g.sh land --hand-in T01 9001",
            b1.display()
        )
    );
    assert!(f.unready().unwrap().contains("nothing to commit"));
    put(&b1, "default_3.profraw", "");
    f.sweep();
    assert!(!b1.join("default_3.profraw").exists());
    put(&b1, "scripts/a.py", "x = 3\n");
    assert_eq!(f.unready(), None);
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-qm", "the hand-in"]);
    let sha = git(&b1, &["rev-parse", "HEAD"]);
    // 461 T133: a stop on a conflict writes its one line, the tree, the tasks and the paths
    f.conflicted(&["scripts/a.py (both changed it)".to_owned()]);
    let said = f.kept(&sha, Some("staged"));
    assert_eq!(said.code, 0);
    // 462 T604: the keep timed its parts, in order, each its span, taken out once
    let parts = f.parts();
    let names: Vec<&str> = parts.iter().map(|p| p.name).collect();
    assert_eq!(names, ["refs", "log", "release", "marks", "next"]);
    assert!(parts.iter().all(|p| p.began <= p.ended));
    assert_eq!(f.parts(), Vec::new());
    // 461 T08: the lane's line where the landing's stood
    assert!(
        said.stdout
            .ends_with("handed in to the lane (make lane for its place)\n"),
        "{}",
        said.stdout
    );
    assert!(!said.stdout.contains("make land F="), "{}", said.stdout);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let done = log
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .rfind(|l| l["event"] == "done")
        .unwrap();
    assert_eq!(
        (&done["commit"], &done["handed_in"], &done["base"]),
        (
            &serde_json::json!(sha),
            &serde_json::json!(true),
            &serde_json::json!("staged")
        )
    );
    let stop = log
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .find(|l| l["event"] == "hand-in-conflict")
        .unwrap();
    assert_eq!(
        (&stop["tasks"], &stop["paths"]),
        (
            &serde_json::json!(["T01"]),
            &serde_json::json!(["scripts/a.py (both changed it)"])
        )
    );
    assert!(pool_of(&root)[0].free());
}

// 461 T44: the kind a tree's builder was briefed as is its last `brief` line's since the take, for its own holder only; none where
// no brief names one - the hand-in's section mode is read from it, never from the builder.
#[test]
fn the_kind_is_the_tree_s_last_brief_since_its_take() {
    let (_dir, root, _e, tree) = held("done-kind", "T01");
    let kind = || {
        super::super::found(&words(&["T01", "9001"]), &tree, "s", "")
            .ok()
            .unwrap()
            .kind()
    };
    assert_eq!(kind(), None);
    let common = common_of(&root);
    let brief = |holder: &str, kind: &str| {
        let line =
            serde_json::json!({"event": "brief", "tree": tree, "detail": holder, "kind": kind});
        builder_tree::log_in(&common, &line);
    };
    brief("9001 T01", "fix");
    brief("9001 T01", "build-half");
    brief("9001 T09", "measurement");
    assert_eq!(kind().as_deref(), Some("build-half"));
    // 468 T28: the last brief's time, as its line stamps it; none where no brief line holds one
    let briefed = || {
        super::super::found(&words(&["T01", "9001"]), &tree, "s", "")
            .ok()
            .unwrap()
            .briefed()
    };
    assert_eq!(briefed(), None);
    let stamped = serde_json::json!({"utc": "2026-12-01T19:25:01Z", "event": "brief", "tree": tree, "detail": "9001 T01", "kind": "build-half"});
    builder_tree::log_in(&common, &stamped);
    assert_eq!(briefed().as_deref(), Some("2026-12-01T19:25:01Z"));
    // a take since: the briefs before it were another hold's
    builder_tree::log_in(
        &common,
        &serde_json::json!({"event": "take", "tree": tree, "detail": "9001 T01"}),
    );
    assert_eq!(kind(), None);
}

// 470 T36: a hand-in's `done` line names the commits of its start base that `origin/main` lacks (`built_on`, merges left out,
// oldest first), so the correctness tier can hold it while one of them is ejected and unrepaired; a tree whose registry records no
// start names none.
#[test]
fn a_hand_in_s_done_line_names_the_commits_its_base_held_beyond_main() {
    let (_dir, root, _e, b1) = held("done-built-on", "T01");
    let h0 = git(&root, &["rev-parse", "HEAD"]);
    let tree0 = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let main = git(
        &root,
        &["commit-tree", &tree0, "-p", &h0, "-m", "main moved"],
    );
    git(&root, &["update-ref", "refs/remotes/origin/main", &main]);
    let p = crate::builder_tree::pool(&b1).unwrap();
    assert_eq!(
        super::super::pool_log::base_held(&p, &b1),
        Vec::<String>::new()
    );
    // no entry of the pool for the path, or a base git cannot read: none named
    let stranger = root.join("not-a-pool-tree");
    assert!(super::super::pool_log::base_held(&p, &stranger).is_empty());
    let bad = l7r_base::builder_pool::Started {
        start: "staging".to_owned(),
        base: "no-such-commit".to_owned(),
    };
    l7r_base::builder_pool::set_started(&common_of(&root), &b1, &bad).unwrap();
    assert!(super::super::pool_log::base_held(&p, &b1).is_empty());
    let mut made = Vec::new();
    for f in ["one.txt", "two.txt"] {
        put(&b1, f, "x\n");
        git(&b1, &["add", "-A"]);
        git(&b1, &["commit", "-qm", f]);
        made.push(git(&b1, &["rev-parse", "HEAD"]));
    }
    // the base a take of main made: a merge of main onto the two, its first parent the second
    let tree2 = git(&b1, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &b1,
        &[
            "commit-tree",
            &tree2,
            "-p",
            &made[1],
            "-p",
            &main,
            "-m",
            "take main",
        ],
    );
    let at = l7r_base::builder_pool::Started {
        start: "staging".to_owned(),
        base,
    };
    l7r_base::builder_pool::set_started(&common_of(&root), &b1, &at).unwrap();
    put(&b1, "scripts/t36.py", "x = 36\n");
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-qm", "the hand-in"]);
    let sha = git(&b1, &["rev-parse", "HEAD"]);
    let f = super::super::found(&words(&["T01", "9001"]), &b1, "s", "").unwrap();
    assert_eq!(f.kept(&sha, Some("staged")).code, 0);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let done = log
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .rfind(|l| l["event"] == "done")
        .unwrap();
    assert_eq!(done["built_on"], serde_json::json!(made));
}

// 497 T48: the same command finishes a fix-up's merge owed in its tree, its `done` line written already; with none owed the tree is
// refused as handed in.
#[test]
fn a_tree_whose_fix_up_s_merge_is_owed_is_found_again_past_its_done_line() {
    use crate::builder_tree::stopped_merge::{mark, Owed};
    let (_dir, root, _e, b1) = held("done-found-owed", "T01");
    let p = builder_tree::pool(&root).unwrap();
    let line = json!({"event": "done", "tree": b1, "detail": "9001 T01", "commit": "abc", "handed_in": true});
    builder_tree::log_line(&p, &line);
    let find = || super::super::found(&words(&["T01", "9001"]), &b1, "x", "");
    let no = find().err().unwrap().stderr;
    assert!(no.contains("was handed in from"), "{no}");
    let owed = Owed {
        repair: "r1".to_owned(),
        batch: "lane-1".to_owned(),
        commit: "abc".to_owned(),
    };
    mark(&b1, &owed).unwrap();
    assert_eq!(find().ok().unwrap().tree(), b1);
}

// 497 T09: work that cannot be kept is not turned back, and its tree stays held.
#[test]
fn a_tree_whose_work_cannot_be_kept_is_not_turned_back() {
    let (_dir, root, _e, b1) = held("done-found-back", "T01");
    put(&b1, "rust/new.rs", "fn new() {}\n");
    let f = super::super::found(&words(&["T01", "9001"]), &b1, "x", "").unwrap();
    let code = ["rust/new.rs".to_owned()];
    assert!(f.turned_back("no-such-commit", &code).is_err());
    assert!(!pool_of(&root)[0].free() && b1.join("rust/new.rs").is_file());
}
