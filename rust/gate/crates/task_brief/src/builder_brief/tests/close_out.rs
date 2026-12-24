// A CLOSE-OUT'S FIX ROUND IS BRIEFED BY THE CLOSE-OUT ITSELF: as an ordinary brief it would be refused on the scheduling policy's
// pick, on the builder count and as the run list's. `CLOSE_OUT=<the procedure task>` (the brief's eleventh word) passes the
// departure test and the count for a fix whose line names that task's round, and its brief line holds the tree for the close-out:
// any other brief of its task (the runner's ordinary brief of a run-list follow-up among them) is refused while that tree is held,
// one builder per task kept.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, past, pool_of, run, words, world};
use crate::builder_tree::Env;

// feature 9001's procedure task T05 and its close-out's fix round T06 (the workflow's `make task-add` title), with the policy giving
// feature 9002 every builder, so T06 departs from the pick
fn closing(root: &std::path::Path) {
    put(
        root,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n- [ ] T05 [kind: docs/tooling] [procedure: process-decision-conversion] convert `SOME_IDENT`\n- [ ] T06 [kind: docs/tooling] SOME_IDENT process-format fix round 1 of T05: /c/l7r-close-out/9001-T05-format1.md, the findings verdict-apply set aside\n- [ ] T07 [kind: docs/tooling] another fix\n",
    );
    put(
        root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n",
    );
    put(
        root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
}

fn ask<'a>(task: &'a str, kind: &'a str, close: &'a str) -> Vec<String> {
    words(&[task, "9001", kind, "", "", "", "", "", "", "", close])
}

#[test]
fn a_close_out_s_fix_round_is_briefed_past_the_pick_and_the_count_and_holds_its_tree() {
    let (dir, root) = world("brief-close-out");
    closing(&root);
    let mut e: Env = env(&dir);
    // the pool full: the one builder's tree held for 9001 T01 (on a ground), the count at one
    e.sched = "a test's held builder".to_owned();
    assert_eq!(past(&ask("T01", "fix", ""), &root, &e, "").code, 0);
    e.sched.clear();
    e.builders = 1;
    // with no CLOSE_OUT the round departs from the pick
    let plain = run(&ask("T06", "fix", ""), &root, &e, "");
    assert_eq!(plain.code, 2, "{}", plain.stdout);
    assert!(
        plain.stderr.contains("departs from the scheduling policy"),
        "{}",
        plain.stderr
    );
    // the close-out's brief: past the pick and the count, said, and logged
    let r = run(&ask("T06", "fix", "T05"), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.starts_with("BUILDER-BRIEF 9001 T06 KIND=fix"),
        "{}",
        r.stdout
    );
    assert!(r.stderr.contains("builder-brief: 9001 T06 is T05's close-out fix round (CLOSE_OUT=T05): briefed past the scheduling policy's pick and the builder count, its tree held for the close-out\n"), "{}", r.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"close_out\":\"T05\""), "{log}");
    let held = pool_of(&root);
    assert!(held.iter().any(|t| t.tasks == ["T06"]), "{held:?}");
    // any other brief of T06 while that tree is held - the runner's ordinary brief of it among them - is refused
    let other = run(&ask("T06", "fix", ""), &root, &e, "");
    assert_eq!(other.code, 2, "{}", other.stdout);
    assert!(
        other.stderr.starts_with(
            "builder-brief: refused - 9001 T06 is held for 9001 T05's close-out fix round in "
        ),
        "{}",
        other.stderr
    );
    assert!(
        other
            .stderr
            .contains("a second brief would start a second builder in its tree"),
        "{}",
        other.stderr
    );
    // the close-out's own brief again (a restart) is its own
    assert_eq!(run(&ask("T06", "fix", "T05"), &root, &e, "").code, 0);
}

#[test]
fn a_close_out_brief_is_refused_where_it_names_no_close_out_s_round() {
    let (dir, root) = world("brief-close-out-refused");
    closing(&root);
    let e = env(&dir);
    for (a, said) in [
        // T01 runs no procedure, so it has no close-out
        (ask("T06", "fix", "T01"), "builder-brief: refused - CLOSE_OUT=T01: 9001 T01 runs no procedure (its line carries no [procedure: <name>] tag), so it has no close-out; a close-out's fix round names the procedure task it closes\n"),
        (ask("T06", "fix", "T09"), "builder-brief: refused - CLOSE_OUT=T09: 9001 has no task T09\n"),
        // T07's line names no round of T05
        (ask("T07", "fix", "T05"), "builder-brief: refused - CLOSE_OUT=T05: 9001 T07's line names no fix round of T05 (the close-out files its round titled `<ident> <step> of T05: ...`)\n"),
        (ask("T06", "build-half", "T05"), "builder-brief: refused - CLOSE_OUT=T05: a close-out's fix round is one task briefed KIND=fix, no REPAIR=\n"),
        (ask("T06,T07", "fix", "T05"), "builder-brief: refused - CLOSE_OUT=T05: a close-out's fix round is one task briefed KIND=fix, no REPAIR=\n"),
    ] {
        let r = run(&a, &root, &e, "");
        assert_eq!(r.code, 2, "{a:?}: {}", r.stdout);
        assert_eq!(r.stderr, said, "{a:?}");
    }
    assert!(pool_of(&root)
        .iter()
        .all(l7r_base::builder_pool::Tree::free));
}

// A round filed in its feature's successor, the feature at the task cap, is briefed there by `CLOSE_OUT=<feature>:T<n>`.
#[test]
fn a_fix_round_filed_in_a_successor_names_its_close_out_by_feature() {
    let (dir, root) = world("brief-close-out-successor");
    closing(&root);
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n- [ ] T06 [kind: docs/tooling] SOME_IDENT process-format fix round 1 of 9001 T05: /c/v.md, the findings\n- [ ] T07 [kind: docs/tooling] SOME_IDENT process-format fix round 1 of T05: /c/v.md\n",
    );
    let e = env(&dir);
    let ask = |task: &str, close: &str| {
        let asked = words(&[task, "9002", "fix", "", "", "", "", "", "", "", close]);
        run(&asked, &root, &e, "")
    };
    for (task, close, said) in [
        ("T06", "9001:T09", "builder-brief: refused - CLOSE_OUT=9001:T09: 9001 has no task T09\n"),
        ("T06", "9001:T01", "builder-brief: refused - CLOSE_OUT=9001:T01: 9001 T01 runs no procedure (its line carries no [procedure: <name>] tag), so it has no close-out; a close-out's fix round names the procedure task it closes\n"),
        ("T07", "9001:T05", "builder-brief: refused - CLOSE_OUT=9001:T05: 9002 T07's line names no fix round of 9001 T05 (the close-out files its round titled `<ident> <step> of 9001 T05: ...`)\n"),
    ] {
        let r = ask(task, close);
        assert_eq!((r.code, r.stderr.as_str()), (2, said));
    }
    let none = ask("T06", "9009:T05");
    let no_spec = "builder-brief: refused - no feature 9009 in this tree (";
    assert!(none.stderr.starts_with(no_spec), "{}", none.stderr);
    let r = ask("T06", "9001:T05");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let note = "builder-brief: 9002 T06 is 9001 T05's close-out fix round (CLOSE_OUT=9001:T05): briefed past";
    assert!(r.stderr.contains(note), "{}", r.stderr);
    // held for that close-out, whose own brief again is its own
    let other = ask("T06", "");
    let held = "builder-brief: refused - 9002 T06 is held for 9001 T05's close-out fix round in ";
    assert!(other.stderr.starts_with(held), "{}", other.stderr);
    assert_eq!(ask("T06", "9001:T05").code, 0);
}

// The world of a close-out that briefs its round from a pool tree the session holds for it, where verdict-apply has committed the
// findings it applied; a round's tree without those commits has its builder redo them, and its hand-in then conflicts when the
// close-out takes it in. Start-base is `develop`: the round filed and promoted, `staging` one commit ahead of `develop`, the clone
// on `develop`'s line; the land doors a script that logs each ask (its words and where it was asked) and exits `code`.
fn staged_world(tag: &str, code: u8) -> (l7r_base::tempdir::TempDir, std::path::PathBuf, Env) {
    let (dir, root) = world(tag);
    closing(&root);
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "file-staged: T05 and its round T06 filed"],
    );
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach"]);
    put(
        &root,
        "docs/applied.md",
        "a finding another hand-in applied\n",
    );
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "another hand-in, on staging alone"],
    );
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", &tip]);
    git(&root, &["checkout", "-q", "main"]);
    let doors = dir.path().join("land-doors");
    let log = dir.path().join("doors.log");
    l7r_gate_core::write_executable(
        &doors,
        &format!(
            "#!/bin/sh\necho \"$* in $(pwd)\" >> {}\necho the door said so\nexit {code}\n",
            log.display()
        ),
    );
    let mut e: Env = env(&dir);
    e.staged = true;
    e.develop = true;
    e.land = vec![doors.to_string_lossy().into_owned(), "land".to_owned()];
    (dir, root, e)
}

fn doors_asked(dir: &l7r_base::tempdir::TempDir) -> String {
    std::fs::read_to_string(dir.path().join("doors.log")).unwrap_or_default()
}

// The round's tree starts at `staging`'s tip, which its line alone would not ask (its procedure task's hand-in is on `develop`); a
// plain brief of the same feature still starts at `develop`'s.
#[test]
fn a_close_out_s_round_starts_at_staging_s_tip_where_its_line_alone_would_start_at_develop() {
    let (dir, root, mut e) = staged_world("brief-close-out-start", 2);
    let tip = git(&root, &["rev-parse", "refs/heads/staging"]);
    let r = run(&ask("T06", "fix", "T05"), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let said = format!("{}{}", r.stdout, r.stderr);
    let at = format!(
        "the tree stands at staging's tip {} ({}",
        &tip[..10],
        crate::builder_tree::CLOSE_OUT_START
    );
    assert!(said.contains(&at), "{said}");
    // asked from the clone, whose HEAD staging holds: no door asked
    assert_eq!(doors_asked(&dir), "");
    e.sched = "a test's plain brief".to_owned();
    e.cap = 2;
    let plain = past(&ask("T01", "fix", ""), &root, &e, "");
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    assert!(
        !format!("{}{}", plain.stdout, plain.stderr).contains("staging's tip"),
        "{}",
        plain.stderr
    );
}

// Asked from a tree that is not the clone, holding commits `staging` lacks (verdict-apply's): they are filed onto `staging` by the
// held tree's door, asked there, before the round's tree is taken; a door that fails refuses the brief, no tree taken; a tree
// whose HEAD `staging` holds asks no door.
#[test]
fn a_close_out_s_own_commits_in_its_tree_are_filed_onto_staging_before_its_round_s_tree_is_taken() {
    let (dir, root, e) = staged_world("brief-close-out-filed", 0);
    let tree = dir.path().join("close-out-tree");
    let at = tree.to_string_lossy().into_owned();
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &at,
            "refs/heads/staging",
        ],
    );
    // on staging's tip: nothing to file, no door asked
    let r = run(&ask("T06", "fix", "T05"), &tree, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(doors_asked(&dir), "");
    put(
        &tree,
        "docs/process/X/CLAUDE.md",
        "a verdict-apply finding applied\n",
    );
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "verdict-apply: round 1"]);
    let r = run(&ask("T06", "fix", "T05"), &tree, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let canon = std::fs::canonicalize(&tree).unwrap();
    assert_eq!(
        doors_asked(&dir),
        format!("land --file-onto-staging HEAD in {}\n", canon.display())
    );
    let note = format!("builder-brief: the close-out's own commits in {} filed onto staging before its round's tree is taken (500 T19): the door said so\n", tree.display());
    assert!(r.stderr.contains(&note), "{}", r.stderr);
}

#[test]
fn a_close_out_s_round_is_refused_where_its_own_commits_cannot_be_filed() {
    let (dir, root, mut e) = staged_world("brief-close-out-unfiled", 1);
    let tree = dir.path().join("close-out-tree");
    let at = tree.to_string_lossy().into_owned();
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &at,
            "refs/heads/staging",
        ],
    );
    put(
        &tree,
        "docs/process/X/CLAUDE.md",
        "a verdict-apply finding applied\n",
    );
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "verdict-apply: round 1"]);
    let head = format!("builder-brief: refused - the close-out's own commits in {} are not on staging, and its round's tree would be built without them (500 T19); filing them failed: ", tree.display());
    let route = "Commit or set aside what stands uncommitted there, then run there: scripts/gates/l7r-gate.sh land --file-onto-staging HEAD, and brief the round again\n";
    let gone = dir
        .path()
        .join("no-such-gate")
        .to_string_lossy()
        .into_owned();
    for (land, said) in [
        (e.land.clone(), "the door said so\n".to_owned()),
        (vec![gone], "the gate binary could not run: ".to_owned()),
        (
            Vec::new(),
            "the gate binary is not known, so its land door cannot run\n".to_owned(),
        ),
    ] {
        e.land = land;
        let r = run(&ask("T06", "fix", "T05"), &tree, &e, "");
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{}", r.stderr);
        assert!(
            r.stderr.starts_with(&format!("{head}{said}")),
            "{}",
            r.stderr
        );
        assert!(r.stderr.ends_with(route), "{}", r.stderr);
    }
    assert!(pool_of(&root)
        .iter()
        .all(l7r_base::builder_pool::Tree::free));
}

// A ROUND FILED WHERE ONLY THE ASKING TREE HOLDS IT: `staging` lacks its line. Committed there, it is filed by the tree's door and
// read again; not committed, or for a brief that is no close-out's, the refusal names that tree and the command that files it.
// Would catch the task said not to exist while it stands in the tree that asked, whichever filing left it there.
#[test]
fn a_task_that_stands_in_the_asking_tree_alone_is_filed_or_said_to_stand_there() {
    let (dir, root, mut e) = staged_world("brief-close-out-own-tree", 0);
    let tree = dir.path().join("close-out-tree");
    let at = tree.to_string_lossy().into_owned();
    let staging = "refs/heads/staging";
    git(&root, &["worktree", "add", "-q", "--detach", &at, staging]);
    let tasks = tree.join("specs/9001-x/tasks.md");
    let round = "- [ ] T18 [kind: docs/tooling] SOME_IDENT process-format fix round 2 of T05: /c/f2.md, the findings set aside\n";
    let held = std::fs::read_to_string(&tasks).unwrap() + round;
    std::fs::write(&tasks, held).unwrap();
    let path = tree.display();
    let stands = format!("builder-brief: refused - T18 is in {path}'s specs/9001-x/tasks.md but not on refs/heads/staging");
    let door = "scripts/gates/l7r-gate.sh land --file-onto-staging HEAD";
    let r = run(&ask("T18", "fix", "T05"), &tree, &e, "");
    assert_eq!(r.code, 2);
    assert!(
        r.stderr.starts_with(&stands)
            && r.stderr
                .contains("It is not committed there: commit it first. "),
        "{}",
        r.stderr
    );
    assert!(r.stderr.contains(door), "{}", r.stderr);
    assert_eq!(doors_asked(&dir), "");
    git(&tree, &["commit", "-qam", "T18 filed"]);
    // no close-out's brief: said, never filed for it
    let r = run(&ask("T18", "fix", ""), &tree, &e, "");
    assert_eq!(r.code, 2);
    assert!(
        r.stderr.starts_with(&stands) && r.stderr.contains(door),
        "{}",
        r.stderr
    );
    assert!(
        !r.stderr
            .contains("It is not committed there: commit it first. "),
        "{}",
        r.stderr
    );
    assert_eq!(doors_asked(&dir), "");
    // a door that leaves staging as it was: asked once, the refusal still the tree's
    let r = run(&ask("T18", "fix", "T05"), &tree, &e, "");
    assert_eq!(r.code, 2);
    assert!(r.stderr.starts_with(&stands), "{}", r.stderr);
    assert_eq!(doors_asked(&dir).lines().count(), 1);
    // the door that files: the round is briefed
    let files = dir.path().join("files");
    l7r_gate_core::write_executable(
        &files,
        "#!/bin/sh\ngit update-ref refs/heads/staging HEAD && echo filed\n",
    );
    e.land = vec![files.to_string_lossy().into_owned()];
    let r = run(&ask("T18", "fix", "T05"), &tree, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.starts_with("BUILDER-BRIEF 9001 T18 "),
        "{}",
        r.stdout
    );
    // a task no tree holds is said not to be there
    let r = run(&ask("T99", "fix", "T05"), &tree, &e, "");
    assert!(
        r.stderr.contains("has no task T99 (make task-add"),
        "{}",
        r.stderr
    );
}
