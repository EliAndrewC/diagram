// A brief whose task's own line names standing evidence of being built is refused before a tree is taken, the withdrawal named;
// `BUILT_OK` briefs it anyway. The two forms: the key of a guard message whose review .tooling/logs/guard-messages.tsv records PASS,
// and the repair that built the task.

use karo_gate_core::ci::fixtures::task_files;
use karo_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, pool_of, run, words, world};

const KEY: &str = "ff8983905809d86d";

// The world's 9001 with T22 and T07a as filed, the repair's and the fix-up's done lines, the key reviewed, `staging` at HEAD.
fn filed(tag: &str) -> (crate::told::Told, std::path::PathBuf, String) {
    let (dir, root) = world(tag);
    task_files(&root.join("specs/open/features/9001-x"), &format!("- [ ] T01 the plain work, its repair r9 never handed in\n- [ ] T22 a refusal renders unreviewed in its suite: red on key {KEY}; bundle it for message-check\n      research: rendering\n- [ ] T07a T07's rebuild (repair r341) extends the ident, never creates it\n- [ ] T30 red on key 0123456789abcdef, a baseline\n"));
    put(
        &root,
        ".tooling/logs/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tno-branch-hooks\trefuse\tad2f28\t\tBLOCKED\n0123456789abcdef\tBASELINE\t40\tx\tnotice\tunreviewed\t\tx\n"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the filings"]);
    karo_gate_task_tree::world::develops(&root);
    let built = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &common_of(&root),
        "builder-pool.log",
        &format!("{{\"utc\": \"2026-12-07T19:24:41Z\", \"event\": \"done\", \"tree\": \"/b1\", \"detail\": \"9001 T07\", \"commit\": \"{built}\", \"repair_of\": \"r341\", \"handed_in\": true}}\n{{\"utc\": \"2026-12-07T19:36:53Z\", \"event\": \"done\", \"tree\": \"/b2\", \"detail\": \"9001 9001:T05\", \"commit\": \"{built}\", \"repair_of\": \"r342\"}}\n{{\"event\": \"done\", \"detail\": \"9001 T01\", \"commit\": \"{}\", \"repair_of\": \"r9\"}}\n", "0".repeat(40)),
    );
    (dir, root, built)
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
#[test]
fn the_2026_12_08_case_a_task_whose_line_names_its_standing_evidence_is_refused_its_withdrawal_named(
) {
    let (dir, root, built) = filed("brief-built");
    let e = env(&dir);
    let short = &built[..10];
    for (task, said) in [
        ("T22", format!("builder-brief: refused - 9001 T22: its line names guard message key {KEY}, which .tooling/logs/guard-messages.tsv records PASS")),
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

fn builder_pool_free(t: &karo_text::builder_pool::Tree) -> bool {
    t.free()
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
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

// The readings the briefs above leave unreached: a fix-up's qualified detail naming the task itself, a detail with no tasks, a done
// line with no commit, and the record read at `staging` where the clone has it.
// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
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
    git(&root, &["rm", "-q", ".tooling/logs/guard-messages.tsv"]);
    git(&root, &["commit", "-qm", "no record"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(refusal(&root, &common, "9001", &key_only(), true, ""), None);
    // a line naming neither form reads nothing
    let plain = (&t22, "- [ ] T22 nothing named".to_owned());
    assert_eq!(refusal(&root, &common, "9001", &[plain], true, ""), None);
    drop(dir);
}

// Catches a task refused for a repair that did not build it. A line that says the repair left it open names no evidence, nor does a
// repair whose done commit touches none of the files the line names; one that touches a named file, or any where the line names no
// file, still does.
// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
#[test]
fn the_2026_12_09_case_a_repair_the_line_says_left_it_open_or_that_touches_none_of_its_files_is_no_evidence(
) {
    use super::super::built::refusal;
    let (dir, root, _) = filed("brief-built-open");
    let common = common_of(&root);
    put(&root, "rust/x/owed.rs", "fn owed() {}\n");
    // the feature's tasks name r429 as it is handed in, so only the readings here clear or keep it
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T40 the fix (repair r429)\n",
    );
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
    let t314 = "- [ ] T314 the lane runner formed no batch (a measure-reader read karo-lane/lane.jsonl); the one open item was the take-main repair r430";
    let t306 = "- [ ] T306 finding f427 (redo, left open by the fix-up c08b459c9a; carried) - the check: it changes `owed.rs` to answer repair r429";
    assert_eq!((refused("T314", t314), refused("T306", t306)), (None, None));
    // a repair whose commit touches a file the line names is evidence still, by its path's tail or whole; a URL is no file, so a
    // line naming only one reads as naming none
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

// Catches a task refused, at every retry of the runner's, for a repair its line names as evidence of what went wrong. A repair is
// the task's own only where the line's head (its text to the first `: `, ` - ` or `; `) names `repair r<n>`, as `T07's rebuild
// (repair r341)` and a plan heading's `T76 repair r554` do, or the line says it will `fix r<n>`. The done commit here touches every
// file the four lines name, so only that reading clears them.
// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
#[test]
fn the_2026_12_16_case_a_line_that_names_a_repair_only_as_its_evidence_is_no_evidence() {
    use super::super::built::refusal;
    let (dir, root, _) = filed("brief-built-cited");
    let common = common_of(&root);
    for f in [
        "specs/open/features/485-task-procedures-by-kind/plan/32-t112-to-t113.md",
        "rust/Cargo.toml",
    ] {
        put(&root, f, "x\n");
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the repairs"]);
    let done = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &common,
        "builder-pool.log",
        &format!("{{\"event\": \"done\", \"detail\": \"485 T76\", \"commit\": \"{done}\", \"repair_of\": \"r554\"}}\n{{\"event\": \"done\", \"detail\": \"main r560\", \"commit\": \"{done}\", \"repair_of\": \"r560\"}}\n"),
    );
    let refused = |key: &str, t: &str, line: &str| {
        let t = t.to_owned();
        refusal(&root, &common, key, &[(&t, line.to_owned())], true, "")
    };
    let cited = [
        ("477", "T586", "- [ ] T586 [kind: local/tooling] the runner's repair brief embeds the tier's whole refusal line, so a long one keeps the builder from starting: check-2820's red on 485 T76 (2026-12-16 ~00:2xZ) listed every file a stacked revert would touch - after 477 T580's comment sweep, most of the tree, an 857 KB lane line - and the runner's brief for integrate repair r554 failed 'claude could not start: Argument list too long (os error 7)', holding tree b2 with no builder; a hand brief of the same repair was 3.5 KB - the runner caps what it carries of the refusal (the files counted, a path to the log) and passes the brief by file or stdin, never argv; and the lane line itself is capped the same way"),
        ("485", "T123", "- [ ] T123 [kind: local/tooling] a tick's plan-archive takes another, still-open task's repair section: 485 T75's tick (9386f72658, 2026-12-15 ~23:3xZ) archived '### T76 repair r554 (...)' and its Approach out of specs/open/features/485-task-procedures-by-kind/plan/32-t112-to-t113.md (-41 lines) into archive/plan-done/062-T75-T76.md while T76's box stood open - the archive moves only the ticked tasks' own sections (a 'T<n> repair' heading is T<n>'s, archived only when T<n> ticks), with a test"),
        ("477", "T599", "- [ ] T599 [kind: local/tooling] two lane fix-ups made the same repair and collided at the main take: lane-529's r557 (missing_errors_doc/missing_panics_doc allows in rust/Cargo.toml, rust/guard/Cargo.toml, rust/phases/Cargo.toml, carried onto staging as 50d88131fa) and lane-530's r558 (3f5af6b4d7, the same allows plus procedure/take/tests.rs lines, landed on main) - taking main into staging stopped on all five files (integrate repair r560, 2026-12-16 ~03:50Z) and every new builder tree was refused until it was mended - (a) a batch's fix-up first takes any fix-up commit already carried onto staging since its batch was cut, re-running the red before fixing anything; (b) a take-main conflict whose two sides added the same lines (or one side a subset of the other) resolves to the union without a repair, with a test for each"),
        ("477", "T600", "- [ ] T600 [kind: local/tooling] builder-brief's already-built check refuses a task that only cites a repair as evidence: 477 T586 and 485 T123 (both naming repair r554, done 5ce1b38cc0) and 477 T599 (naming r560, done 47c0b4784e) were each refused by the runner on every retry though no repair built them - the check reads a repair as the task's own only where the line says it does that repair's work (a 'repair r<n>' heading or 'fix r<n>'), not where it names r<n> in its evidence, with a test on those three lines"),
    ];
    let evidence: Vec<String> = cited
        .iter()
        .filter_map(|(key, t, line)| refused(key, t, line).map(|r| format!("{key} {t}: {r:?}")))
        .collect();
    assert_eq!(evidence, Vec::<String>::new());
    // the line's own work under a repair still is: its head naming it, a plan heading's form, or `fix r<n>` anywhere
    for (r, line) in [
        (
            "r554",
            "- [ ] T77 T76 repair r554 (the archive) - its section rebuilt",
        ),
        (
            "r560",
            "- [ ] T77 [kind: local/tooling] the take, broken: fix r560 so main lands",
        ),
    ] {
        assert!(
            matches!(refused("485", "T77", line), Some(Err(w)) if w.contains(&format!("names repair {r}"))),
            "{line}"
        );
    }
    drop(dir);
}

// A repair the line's head names as the incident behind it is no evidence of being built, in two forms: a task filed once its
// repair was handed in, the done commit's own tree naming the repair nowhere in the feature's tasks; and a task filed shortly
// before the hand-in of a repair that takes main. Words that stood in a note as the repair was handed in, and became a box later,
// stay evidence, as does a line that will `fix` a taking of main its feature named by then.
// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
#[test]
fn the_2026_12_19_case_a_repair_named_as_the_incident_behind_a_line_is_no_evidence() {
    use super::super::built::refusal;
    let (dir, root, _) = filed("brief-built-incident");
    let common = common_of(&root);
    let t29 = "- [ ] T29 [bugfix] [kind: mechanism/tooling] an ident says once why a whole test file cites no rule of it, not once a test (trial 6, 495 T23, and repair r643, 2026-12-19): citing one function put 75 entries into one file";
    let fix = "- [ ] T31 the take, broken: fix r643 so main lands";
    task_files(&root.join("specs/open/features/9001-x"), &format!("- [ ] T07 the ident\n      folded in: T07's rebuild (repair r341) extends it, never creates it [late: b1 held T07]\n{t29}\n{fix}\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the hand-ins"]);
    let done = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let line = |detail: &str, r: &str| {
        serde_json::json!({"event": "done", "detail": detail, "commit": done, "repair_of": r})
            .to_string()
    };
    let log = [
        line("9001 T07", "r341"),
        line("9001 T363", "r450"),
        line("main r643", "r643"),
    ];
    put(&common, "builder-pool.log", &(log.join("\n") + "\n"));
    let refused = |t: &str, line: &str| {
        let t = t.to_owned();
        refusal(&root, &common, "9001", &[(&t, line.to_owned())], true, "")
    };
    let t381 = "- [ ] T381 [kind: local/tooling] archive/index.json lists a part no such file holds (119 listed, 118 on disk, found by T363's repair r450)";
    assert_eq!((refused("T381", t381), refused("T29", t29)), (None, None));
    let t07a = "- [ ] T07a T07's rebuild (repair r341) extends it, never creates it";
    for (t, line, r) in [("T07a", t07a, "r341"), ("T31", fix, "r643")] {
        assert!(
            matches!(refused(t, line), Some(Err(w)) if w.contains(&format!("names repair {r}"))),
            "{line}"
        );
    }
    drop(dir);
}

// Would catch: the pool's log parsed whole for the evidence, or read again for each pick of one walk, and an answer given from another walk.
// The log emptied within a walk changes nothing it says, since it was read at its first ask.
// Asserts BUILDER_BRIEF_FROM_TOOLING.built_already_refused.
#[test]
fn a_walk_reads_the_repairs_answers_once_through_the_logs_kept_index() {
    let (dir, root, _) = filed("brief-built-once");
    let common = common_of(&root);
    let lines = [
        (
            &"T07a".to_owned(),
            "- [ ] T07a T07's rebuild (repair r341)".to_owned(),
        ),
        (&"T01".to_owned(), "- [ ] T01 its repair r9".to_owned()),
    ];
    let found = |i: usize| {
        crate::builder_brief::built::found(&root, &common, "9001", &lines[i..=i], true)
            .map(|(t, _)| t.to_owned())
    };
    let some = Some("T07a".to_owned());
    let walk = karo_queue::builder_queue::memo::Scope::begin();
    assert_eq!([found(0), found(1)], [some.clone(), None]);
    let index = std::fs::read_dir(common.join("karo-cache")).unwrap();
    let names = index.map(|e| e.unwrap().file_name().into_string().unwrap());
    let kept = names.filter(|n| n.starts_with("kept-builder-pool.log-"));
    assert_eq!(kept.count(), 1);
    std::fs::write(common.join("builder-pool.log"), "").unwrap();
    assert_eq!(found(0), some);
    drop(walk);
    assert_eq!(found(0), None);
    drop(dir);
}
