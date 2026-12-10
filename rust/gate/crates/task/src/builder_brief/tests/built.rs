//! 477 T159, red first: on 2026-12-08 at 00:57Z the session briefed 481 T22 and T07a 19 s apart, and each builder withdrew its task
//! as already built (657b3cf132, c3d7624a5d). T22's line asked a review of guard message key ff8983905809d86d, which lane-283's
//! fix-up r342 (beed8e9b3e) had recorded PASS in docs/records/guard-messages.tsv; T07a's line named the repair that built it, T07's rebuild
//! under r341 (4ef51085d7). A brief whose task's own line names such evidence, standing, is refused before a tree is taken, the
//! withdrawal named; `BUILT_OK` briefs it anyway.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, pool_of, run, words, world};

const KEY: &str = "ff8983905809d86d";

/// The world's 9001 with T22 and T07a as filed, the repair's and the fix-up's done lines, the key reviewed, `staging` at HEAD.
fn filed(tag: &str) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf, String) {
    let (dir, root) = world(tag);
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("- [ ] T01 the plain work, its repair r9 never handed in\n- [ ] T22 a refusal renders unreviewed in its suite: red on key {KEY}; bundle it for message-check\n      research: rendering\n- [ ] T07a T07's rebuild (repair r341) extends the ident, never creates it\n- [ ] T30 red on key 0123456789abcdef, a baseline\n"),
    );
    put(
        &root,
        "docs/records/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tno-branch-hooks\trefuse\tad2f28\t\tBLOCKED\n0123456789abcdef\tBASELINE\t40\tx\tnotice\tunreviewed\t\tx\n"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the filings"]);
    let built = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &common_of(&root),
        "builder-pool.log",
        &format!("{{\"utc\": \"2026-12-07T19:24:41Z\", \"event\": \"done\", \"tree\": \"/b1\", \"detail\": \"9001 T07\", \"commit\": \"{built}\", \"repair_of\": \"r341\", \"handed_in\": true}}\n{{\"utc\": \"2026-12-07T19:36:53Z\", \"event\": \"done\", \"tree\": \"/b2\", \"detail\": \"9001 9001:T05\", \"commit\": \"{built}\", \"repair_of\": \"r342\"}}\n{{\"event\": \"done\", \"detail\": \"9001 T01\", \"commit\": \"{}\", \"repair_of\": \"r9\"}}\n", "0".repeat(40)),
    );
    (dir, root, built)
}

#[test]
fn the_2026_12_08_case_a_task_whose_line_names_its_standing_evidence_is_refused_its_withdrawal_named(
) {
    let (dir, root, built) = filed("brief-built");
    let e = env(&dir);
    let short = &built[..10];
    for (task, said) in [
        ("T22", format!("builder-brief: refused - 9001 T22: its line names guard message key {KEY}, which docs/records/guard-messages.tsv records PASS")),
        ("T07a", format!("builder-brief: refused - 9001 T07a: its line names repair r341, whose done commit {short} (9001 T07) is on staging")),
    ] {
        let r = run(&words(&[task, "9001", "fix"]), &root, &e, "");
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{task}: {}", r.stderr);
        assert!(r.stderr.starts_with(&said), "{task}: {}", r.stderr);
        assert!(r.stderr.contains(&format!("make task-withdraw F=9001 T={task} WHY=")), "{}", r.stderr);
        assert!(r.stderr.contains("BUILT_OK=\"<why, two words or more>\""), "{}", r.stderr);
    }
    assert!(
        pool_of(&root).iter().all(builder_pool_free),
        "a refused brief took a tree"
    );
    drop(dir);
}

fn builder_pool_free(t: &l7r_shared::builder_pool::Tree) -> bool {
    t.free()
}

#[test]
fn evidence_that_does_not_stand_refuses_nothing_and_built_ok_briefs_it_anyway() {
    // T01's repair r9 has a done line whose commit no branch holds; T30's key is a baseline, never reviewed
    for (tag, task) in [("brief-built-r9", "T01"), ("brief-built-base", "T30")] {
        let (dir, root, _) = filed(tag);
        let r = run(&words(&[task, "9001", "fix"]), &root, &env(&dir), "");
        assert_eq!(r.code, 0, "{task}: {}", r.stderr);
        assert!(!r.stderr.contains("its line names"), "{}", r.stderr);
        drop(dir);
    }
    let (dir, root, _) = filed("brief-built-ok");
    let mut e = env(&dir);
    e.built = "read 4ef51085d7, the ident is still made there".to_owned();
    let r = run(&words(&["T07a", "9001", "fix"]), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("builder-brief: 9001 T07a: its line names repair r341"),
        "{}",
        r.stderr
    );
    assert!(
        r.stderr.contains("briefed on BUILT_OK: read 4ef51085d7"),
        "{}",
        r.stderr
    );
    drop(dir);
}

/// The readings the briefs above leave unreached: a fix-up's qualified detail naming the task itself, a detail with no tasks, a done
/// line with no commit, and the record read at `staging` where the tier is `staged`.
#[test]
fn a_repair_s_own_task_and_a_line_with_no_commit_are_no_evidence_and_staged_reads_staging() {
    use super::super::built::refusal;
    let (dir, root, built) = filed("brief-built-parts");
    let common = common_of(&root);
    put(
        &common,
        "builder-pool.log",
        &format!("{{\"event\": \"done\", \"detail\": \"477 477:T121,9001:T07a\", \"commit\": \"{built}\", \"repair_of\": \"r341\"}}\n{{\"event\": \"done\", \"detail\": \"9001\", \"repair_of\": \"r341\"}}\n"),
    );
    let (t07a, t22) = ("T07a".to_owned(), "T22".to_owned());
    let line = |t: &str| format!("- [ ] {t} T07's rebuild (repair r341); red on key {KEY}");
    // the fix-up named T07a itself: its own hand-in, no evidence; the key, read from the clone's file, still is
    let own = refusal(&root, &common, "9001", &[(&t07a, line("T07a"))], false, "");
    assert!(
        matches!(&own, Some(Err(w)) if w.contains(&format!("key {KEY}"))),
        "{own:?}"
    );
    // at staged the record is staging's: staging's holds the key, and a staging with none holds no key
    let key_only = || vec![(&t22, format!("- [ ] T22 red on key {KEY}"))];
    assert!(matches!(
        refusal(&root, &common, "9001", &key_only(), true, ""),
        Some(Err(_))
    ));
    git(&root, &["rm", "-q", "docs/records/guard-messages.tsv"]);
    git(&root, &["commit", "-qm", "no record"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(refusal(&root, &common, "9001", &key_only(), true, ""), None);
    // a line naming neither form reads nothing
    let plain = (&t22, "- [ ] T22 nothing named".to_owned());
    assert_eq!(refusal(&root, &common, "9001", &[plain], true, ""), None);
    drop(dir);
}

/// 477 T333, red first: on 2026-12-09 the check refused 477 T314, whose line names the take-main repair r430 as the one item open
/// when the runner formed no batch, and T306, whose finding was left open by r429's fix-up c08b459c9a - neither built by its repair,
/// each briefed on `BUILT_OK` by hand. A line that says the repair left it open names no evidence, nor does a repair whose done commit
/// touches none of the files the line names; one that touches a named file, or a line naming none (T07a), still does.
#[test]
fn the_2026_12_09_case_a_repair_the_line_says_left_it_open_or_that_touches_none_of_its_files_is_no_evidence(
) {
    use super::super::built::refusal;
    let (dir, root, _) = filed("brief-built-open");
    let common = common_of(&root);
    put(&root, "rust/x/owed.rs", "fn owed() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the fix-up"]);
    let fixup = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &common,
        "builder-pool.log",
        &format!("{{\"event\": \"done\", \"detail\": \"9001 T274,T276\", \"commit\": \"{fixup}\", \"repair_of\": \"r429\"}}\n{{\"event\": \"done\", \"detail\": \"main r430\", \"commit\": \"{fixup}\", \"repair_of\": \"r430\"}}\n"),
    );
    let refused = |t: &str, line: &str| {
        let t = t.to_owned();
        refusal(&root, &common, "9001", &[(&t, line.to_owned())], true, "")
    };
    let t314 = "- [ ] T314 the lane runner formed no batch (a measure-reader read l7r-lane/lane.jsonl); the one open item was the take-main repair r430";
    let t306 = "- [ ] T306 finding f427 (redo, left open by the fix-up c08b459c9a; carried) - the check: it changes `owed.rs` to answer repair r429";
    assert_eq!((refused("T314", t314), refused("T306", t306)), (None, None));
    // a repair whose commit touches a file the line names is evidence still, by its path's tail or whole
    // ...but a URL is no file, so a line naming only one reads as naming none
    for named in [
        "`owed.rs`",
        "rust/x/owed.rs,",
        "<https://example.org/a.html>",
    ] {
        let line = format!("- [ ] T40 the fix in {named} (repair r429)");
        assert!(
            matches!(refused("T40", &line), Some(Err(w)) if w.contains("names repair r429")),
            "{line}"
        );
    }
    drop(dir);
}
