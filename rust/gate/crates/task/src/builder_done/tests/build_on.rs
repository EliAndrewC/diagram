//! A done commit not yet carried (moved out of `tests.rs` with `build_on.rs`, 463 T101): a handout waiting on its carry with no apply
//! program, building on it with one (461 T09), refused where that apply does not end verified; and what a landing carries.

use super::*;

/// With no apply program known (`env.apply` empty, the gate binary not found) a handout cannot build on the task's own done commit,
/// so it waits for the carry, as before 461 T09 (451 T398).
#[test]
fn with_no_apply_program_a_task_is_handed_no_tree_while_its_own_done_commit_waits_on_its_carry() {
    let (_dir, root, e, b1) = held("done-handout", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    let first = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // the closing half's handout before the build half's carry: refused with the carry, alone or in a bundle, nothing taken
    for tasks in ["T01", "T03,T01"] {
        let took = builder_tree::run(&words(&["take", tasks, "9001"]), &root, &e);
        assert_eq!((took.code, took.stdout.as_str()), (2, ""));
        assert_eq!(
            took.stderr,
            format!(
                "builder-tree: refused - no tree handed out: refs/l7r/done/9001-T01 ({}, \"9001 T01: the build half\") is done and not yet carried - carry it first: make carry FROM={} COMMIT={first}\n  a handout starts at the clone's HEAD, so this task's next builder would start without that commit's work\n",
                &first[..10],
                b1.display()
            )
        );
        assert!(pool_of(&root)[0].free());
    }
    // another task's handout, and another feature's task of the same id, wait on nothing
    let other = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(other.code, 0);
    assert_eq!(Path::new(other.stdout.trim()), b1);
    assert_eq!(
        builder_tree::run(&words(&["release", "T02", "9001"]), &root, &e).code,
        0
    );
    let alike = builder_tree::run(&words(&["take", "T01", "77"]), &root, &e);
    assert_eq!(alike.code, 0);
    assert_eq!(
        builder_tree::run(&words(&["release", "T01", "77"]), &root, &e).code,
        0
    );
    // carried: the task's next builder is handed its tree, at a HEAD that holds the build half's work
    git(&root, &["cherry-pick", &first]);
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(took.code, 0);
    assert_eq!(Path::new(took.stdout.trim()), b1);
    assert!(b1.join("scripts/n.py").exists());
}

/// 461 T09 (plan D14): a task's next builder is handed its tree while its earlier done commit waits on its carry - the commit
/// applied onto the clone's HEAD uncommitted - and its done supersedes the earlier ref: one ref, one commit of both halves.
#[test]
fn a_closing_half_handed_out_before_its_build_half_s_carry_builds_on_it_and_its_done_leaves_one_ref(
) {
    let (dir, root, mut e, b1) = held("done-builds-on", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    let first = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // (461 T151) the round arbiter's fix the build half's hand-in kept pending names that commit
    let pending = common_of(&root).join("arbiter-fix-landing.json");
    let entry = |commit: &str| json!([{"trigger": "ask:f", "feature": "9001-x", "task": "T01", "commit": commit}]);
    std::fs::write(&pending, entry(&first).to_string()).unwrap();
    let kept =
        || -> Value { serde_json::from_str(&std::fs::read_to_string(&pending).unwrap()).unwrap() };
    // the clone moves on before the closing half's handout: its base is the clone's HEAD, the build half applied on it
    commit(&root, "scripts/m.py", "m = 1\n");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    assert_eq!(Path::new(took.stdout.trim()), b1);
    assert!(took.stderr.contains(&format!(
        "builder-tree: it builds on refs/l7r/done/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: applied onto the clone's HEAD uncommitted - the builder's done supersedes it\n",
        &first[..10]
    )));
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "A  scripts/n.py");
    assert!(b1.join("scripts/m.py").exists());
    // (461 T151) ...and is read in the tree built on it, whose hand-in commits that work again
    assert_eq!(kept()[0]["tree"], json!(b1.to_string_lossy()));
    // the door as T05 built it: run in the tree, the commit by its sha alone
    let args = std::fs::read_to_string(dir.join("apply.sh.args")).unwrap();
    let at = b1.canonicalize().unwrap();
    assert_eq!(
        args,
        format!("{}\nland\n--carry\n--no-commit\n\n{first}\n", at.display())
    );
    // the closing half's done: one commit of both halves on the handout's base, the one ref moved to it
    put(&b1, "scripts/o.py", "o = 1\n");
    // (461 T151) an entry another tree's hand-in of T01 wrote and never ended is superseded as this one ends, said
    let mut both = kept();
    let stale = json!({"trigger": "ask:g", "feature": "9001-x", "task": "T01", "tree": "/gone/b9"});
    both.as_array_mut().unwrap().push(stale);
    std::fs::write(&pending, both.to_string()).unwrap();
    let said = done(&root, &e, "T01", "9001 T01: the closing half", "");
    assert_eq!(said.code, 0);
    assert!(
        said.stdout
            .contains("arbiter-fix: ask:g is no longer pending on 9001-x T01 - "),
        "{}",
        said.stdout
    );
    assert_eq!(refs(&root), "refs/l7r/done/9001-T01");
    let second = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_ne!(second, first);
    // (461 T151) the entry is the closing half's commit's, no tree's: the landing whose HEAD holds that commit settles it
    assert_eq!(kept(), entry(&second));
    assert!(!super::super::holds(&root, &second) && super::super::holds(&root, &head));
    assert_eq!(git(&root, &["log", "-1", "--format=%P", &second]), head);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &second]),
        "scripts/n.py\nscripts/o.py"
    );
    assert!(!list(&root, &e).contains(&first[..10]));
    // (461 T151) a carry's pick of the commit is held too: the author's time and the subject are what a pick keeps
    git(&root, &["cherry-pick", &second]);
    assert!(super::super::holds(&root, &second));
}

/// 461 T09: an apply that does not end verified (its conflict, its failed end, a program that does not start) hands no tree out -
/// the tree put back clean at the clone's HEAD and free, the carry named - and logs nothing it built on.
#[test]
fn a_handout_whose_apply_does_not_end_verified_is_refused_with_the_tree_put_back_free() {
    let (dir, root, mut e, b1) = held("done-apply-fails", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    let first = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let named = format!(
        "builder-tree: refused - no tree handed out: the handout could not build on refs/l7r/done/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: its no-commit apply onto the clone's HEAD did not end verified - ",
        &first[..10]
    );
    let carry = format!(
        "\n  the tree is put back at the clone's HEAD and free; carry it first: make carry FROM={} COMMIT={first}\n",
        b1.display()
    );
    let stubs = [
        (
            "git cherry-pick -n \"$5\" >/dev/null 2>&1\necho 'carry: 1 path(s) unmerged' >&2\nexit 2",
            "it exited 2:\ncarry: 1 path(s) unmerged",
        ),
        (
            "git cherry-pick -n \"$5\" >/dev/null 2>&1\necho NOT VERIFIED\nexit 1",
            "it exited 1:\nNOT VERIFIED",
        ),
    ];
    for (body, why) in stubs {
        e.apply = applier(&dir, body);
        let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
        assert_eq!((took.code, took.stdout.as_str()), (2, ""));
        assert!(
            took.stderr.ends_with(&format!("{named}{why}{carry}")),
            "{}",
            took.stderr
        );
        assert!(pool_of(&root)[0].free());
        assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
        assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    }
    e.apply = vec!["/no/such/apply".to_owned()];
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(took.code, 2);
    assert!(took
        .stderr
        .contains(&format!("{named}it did not start (/no/such/apply: ")));
    assert!(took.stderr.ends_with(&carry));
    assert!(pool_of(&root)[0].free());
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(!log.contains("\"builds-on\""));
    assert_eq!(refs(&root), "refs/l7r/done/9001-T01");
}

/// What `make land` carries (451 T397 part (c)): the landed tasks' done commits HEAD lacks, each once - two tasks of one bundle
/// share a commit - oldest first by its author's time, whatever order they were made in; a commit HEAD holds and a task not landed
/// are left.
#[test]
fn the_commits_a_landing_carries_are_its_tasks_uncarried_ones_once_and_oldest_first() {
    let (_dir, root) = layout_world("done-to-carry");
    git(&root, &["checkout", "-q", "-b", "side"]);
    let at = |rel: &str, when: u64| {
        put(&root, rel, "x\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", rel, &format!("--date=@{when}")]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let newer = at("n.txt", 1_700_000_000);
    let older = at("o.txt", 1_600_000_000);
    git(&root, &["checkout", "-q", "-"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    for (task, sha) in [
        ("T01", &newer),
        ("T02", &older),
        ("T03", &older),
        ("T04", &head),
        ("T05", &newer),
    ] {
        git(
            &root,
            &["update-ref", &format!("refs/l7r/done/9001-{task}"), sha],
        );
    }
    let tasks: Vec<String> = ["T01", "T02", "T03", "T04"]
        .iter()
        .map(|t| (*t).to_owned())
        .collect();
    assert_eq!(
        super::super::to_carry(&root, "specs/9001-x", &tasks).unwrap(),
        vec![
            (
                older,
                vec![
                    "refs/l7r/done/9001-T02".to_owned(),
                    "refs/l7r/done/9001-T03".to_owned()
                ]
            ),
            (newer, vec!["refs/l7r/done/9001-T01".to_owned()]),
        ]
    );
    assert!(super::super::to_carry(&root, "9001", &["T09".to_owned()])
        .unwrap()
        .is_empty());
}

/// 470 T85: a task's own done commit that no longer applies clean - its build half handed in a day before, the clone moved under it
/// (470 T73 and T59, 2026-12-03 ~13:25Z and 13:44Z) - is handed out by its BRIEF with the conflict left in the tree for its builder,
/// as an integrate repair's is (461 T95): before, the brief's handout put the tree back and refused, so no builder could be given the
/// tree to resolve it. A measurement's words carry the keep beside its share; a bare `make builder-tree` is still refused, the carry
/// named.
#[test]
fn a_brief_over_its_task_s_own_done_commit_in_conflict_hands_the_tree_out_with_the_conflict_in_it()
{
    let (dir, root, mut e, b1) = held("done-own-conflict", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    let first = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // the clone moved under it: the build half no longer applies clean
    commit(&root, "scripts/n.py", "n = 3\n");
    let plain = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(plain.code, 2, "{}", plain.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    // RED FIRST: refused as the bare handout is, the tree put back free
    let r = crate::builder_brief::run(&words(&["T01", "9001", "closing-half"]), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.contains(&format!("builder-tree: it builds on refs/l7r/done/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: applied onto the clone's HEAD uncommitted, IN CONFLICT - left unmerged for the builder: scripts/n.py (resolve each, `git add` it; the builder's done supersedes it)\n", &first[..10])), "{}", r.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "AA scripts/n.py");
    // resolved and added, the closing half's done supersedes the build half's ref: one ref, one commit of both
    put(&b1, "scripts/n.py", "n = 4\n");
    git(&b1, &["add", "--", "scripts/n.py"]);
    let closed = done(&root, &e, "T01", "9001 T01: the closing half", "");
    assert_eq!(closed.code, 0, "{}", closed.stderr);
    assert_eq!(refs(&root), "refs/l7r/done/9001-T01");
    let second = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_ne!(second, first);
    // a measurement's handout: the keep read past its share's word
    commit(&root, "scripts/n.py", "n = 5\n");
    let kept = builder_tree::run(
        &words(&["take", "T01", "9001", "measurement", "conflict-kept"]),
        &root,
        &e,
    );
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(
        kept.stderr
            .contains("IN CONFLICT - left unmerged for the builder: scripts/n.py"),
        "{}",
        kept.stderr
    );
}
