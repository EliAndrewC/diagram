// A REPAIR'S BRIEF: a batch's fix-up briefed at its ref with no done ref, its RED line, and the staged integrate repairs lined and
// taken as filed.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::write_executable;
use karo_lane_facts::builder_brief::parse;
use karo_queue::builder_queue::repairs::Repair;
use karo_text::builder_pool;

use super::{ask_of, common_of, env, pool_of, real_length, run, words, world};
use crate::builder_done::Words;
use crate::builder_tree::Env;

// A red batch's ONE fix-up is briefed for the lane's entry alone (`KIND=fixup REPAIR=`), as filed - its tasks every task of the
// batch, another feature's qualified, whose lines are not read; its tree handed out AT the batch's ref; its block naming where it
// stands, what is red, the coverage run it owes and the hand-in that makes its one commit. Its done is kept with the entry it
// answers and no done ref: the tasks' refs are the batch's own changes.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_batch_s_fix_up_is_briefed_at_its_ref_and_kept_with_no_done_ref() {
    let (dir, root) = world("brief-fixup");
    let e = env(&dir);
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "as carried"],
    );
    let at = "refs/karo/batch/9001-1";
    git(&root, &["update-ref", at, &base]);
    let units: Vec<String> = (1..=6)
        .map(|n| format!("\"rust/x/src/f{n}.rs cover-run\""))
        .collect();
    put(
        &common_of(&root),
        "karo-lane/repairs.jsonl",
        &format!("{{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T01\", \"9002:T07\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [{}], \"attempt\": \"/l/9001-1-1.log\"}}\n", units.join(", ")),
    );
    put(
        &common_of(&root),
        "karo-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\", \"bbb\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"n\": 1, \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\", \"bbb\"]}}\n"),
    );
    let tasks = "9001:T01,9002:T07";
    // a fix-up's builder is fresh whatever builder-reuse says
    karo_os::testkit::knobs::write(&root, &serde_json::json!({"builder-reuse": {"state": "warm"}, "review-tier": {"state": "builder"}}).to_string());
    let ask = |repair: &str| {
        let a = [tasks, "9001", "fixup", "", "", "rust/x", "", "", repair];
        run(&words(&a), &root, &e, "")
    };
    // no entry named: refused before any tree is taken
    let unnamed = ask("");
    assert_eq!(unnamed.code, 2);
    assert!(
        unnamed.stderr
            .starts_with("builder-brief: refused - KIND=fixup is a red batch's one fix-up, briefed only for the lane's entry")
    );
    assert!(pool_of(&root).is_empty());
    let r = ask("r1");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = root.with_file_name("b1");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    let marker = parse(&r.stdout).unwrap();
    assert_eq!(
        (marker.task.as_str(), marker.kind.as_str()),
        (tasks, "fixup")
    );
    let line = format!("REPAIR r1 (batch 9001-1, fixup): your tree stands AT {at} ({}), the batch's 2 change(s) as the lane carried them, committed. RED: rust/x/src/f1.rs cover-run; rust/x/src/f2.rs cover-run; rust/x/src/f3.rs cover-run; rust/x/src/f4.rs cover-run (+2 more, in the gate's output). Read first: the gate's output /l/9001-1-1.log\n", &base[..10]);
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    assert!(r.stdout.contains("\nSTOP POINT (fix-up): fix EVERY red"));
    assert!(r.stdout.contains(
        "\nCHECKS: `make crate-checks CRATE=\"rust/x\"` - lint-fix, test, then COVERAGE, to the first red. Long runs: repeat `timeout 170 make ...` till done, no turn end.\n"
    ));
    let hand = format!("\nHAND IN last, every check clean: `make builder-done T={tasks} F=9001 MSG=\"<subject>\"` [GUARD=\"<why>\"] makes your ONE commit and moves {at} onto it. A refusal: answer, rerun.\n");
    assert!(r.stdout.contains(&hand), "{}", r.stdout);
    assert!(r.stdout.contains(
        "Read first: docs/instructions/builder/common.md, fixup.md. Scratch: `/tmp/9001-t01-*`; builds, repo copies: `"
    ));
    assert!(!r.stdout.contains("plan-section"), "{}", r.stdout);
    assert!(r.stdout.contains("\nMake no advisor call.\n"));
    assert!(!r.stdout.contains("as if coverage ran"));
    let n = real_length(&r.stdout, &dir);
    assert!(n < 2000, "{n}");
    // no fold, no head start
    assert!(!r.stdout.contains("HEAD START"), "{}", r.stdout);
    // the hold is the entry's tasks, and the brief's line names the entry
    assert_eq!(pool_of(&root)[0].tasks, ["9001:T01", "9002:T07"]);
    let log = || std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log().contains("\"kind\":\"fixup\",\"repair\":\"r1\",\"outside\":true,\"reuse\":\"fresh\"")
    );
    assert!(!r.stderr.contains("builder-reuse is warm"), "{}", r.stderr);
    // its end, as the hand-in keeps it
    put(&tree, "notes/a.md", "a test\n");
    let f = crate::builder_done::found(
        &words(&[tasks, "9001"]),
        &root,
        Words::plain("the fix-up", ""),
    )
    .ok()
    .unwrap();
    assert_eq!(f.repair().as_deref(), Some("r1"));
    assert_eq!(f.common(), common_of(&root));
    assert_eq!(f.unfit(), None);
    f.fixed_line(&"c".repeat(40));
    let kept = f.fixed_end(&"c".repeat(40), at);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let said = format!("builder-done: {} committed as cccccccccc (\"the fix-up\"), the batch's ONE fix-up: {at} moved onto it, the batch's next attempt (make lane for its place) - no done ref, no hand-in of its own\n", tree.display());
    assert!(kept.stdout.starts_with(&said), "{}", kept.stdout);
    let last = log().lines().last().unwrap().to_owned();
    assert!(last.contains("\"event\":\"release\"") || log().contains("\"repair_of\":\"r1\""));
    let done = log()
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap()
        .to_owned();
    assert!(done.contains("\"repair_of\":\"r1\"") && !done.contains("handed_in"));
    assert_eq!(
        git(
            &root,
            &["for-each-ref", "--format=%(refname)", "refs/karo/done"]
        ),
        ""
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
}

// A fix-up's RED line names every red where they are few, and each superseded fix-up folded into it names its pick on a line of its
// own.
#[test]
fn a_fix_up_s_red_line_names_few_reds_whole_and_each_folded_pick() {
    // few reds: every one named, none counted
    let few = Repair {
        kind: "fixup".to_owned(),
        units: vec!["rust/x lint".to_owned()],
        ..Repair::default()
    };
    assert!(
        super::super::repair_line(&few, std::path::Path::new("/nowhere"))
            .contains("RED: rust/x lint. Read first: ")
    );
    // a superseded fix-up folded in names its pick, each on a line of its own
    let folded = |repair: &str, batch: &str, commit: &str| {
        karo_queue::builder_queue::repairs::folded::Folded {
            repair: repair.to_owned(),
            batch: batch.to_owned(),
            commit: commit.to_owned(),
        }
    };
    let head = Repair {
        folded: vec![
            folded("r124", "lane-78", "aaa"),
            folded("r126", "lane-80", "bbb"),
        ],
        ..few
    };
    let said = super::super::repair_line(&head, std::path::Path::new("/nowhere"));
    let picks = "\nHEAD START, first: `git cherry-pick -n aaa` - fix-up r124 of batch lane-78, ended superseded and folded into this one; its work on the same reds\nHEAD START, first: `git cherry-pick -n bbb` - fix-up r126 of batch lane-80, ended superseded and folded into this one; its work on the same reds";
    assert!(said.ends_with(picks), "{said}");
    // the lane's lint head start is named first, before any folded pick
    let linted = Repair {
        linted: Some(karo_queue::builder_queue::repairs::linted::Linted {
            commit: "ccc".to_owned(),
            crates: vec!["rust/x".to_owned(), "rust/y".to_owned()],
        }),
        ..head
    };
    let said = super::super::repair_line(&linted, std::path::Path::new("/nowhere"));
    let lint = "\nHEAD START, first: `git cherry-pick -n ccc` - the lane's clippy --fix and format of rust/x rust/y; mend only what is still red after it";
    assert!(said.ends_with(&format!("{lint}{picks}")), "{said}");
}

// A `why` `main` repair (the taking of main could not finish its merge) is briefed as filed - `T=r<n> F=main`, its id its task, no
// feature directory read, no task line, no departure asked - its tree handed out at `staging` with the land crate's `--keep merge
// <main>` door run there, its block exporting no feature and naming no plan section; a revert that cannot be made and a red merge
// each say where the tree stands; a `with` entry's line names its carry back.
#[test]
fn a_staged_integrate_repair_is_briefed_at_staging_with_its_conflict_kept() {
    let (dir, root) = world("brief-main");
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let staging = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "staging"],
    );
    git(&root, &["update-ref", "refs/heads/staging", &staging]);
    let main = git(
        &root,
        &[
            "commit-tree",
            &tree_of,
            "-p",
            "HEAD",
            "-m",
            "a filing on main",
        ],
    );
    let attempt = format!(
        "git merge of origin/main {} into staging {}, aborted",
        &main[..10],
        &staging[..10]
    );
    put(
        &common_of(&root),
        "karo-lane/repairs.jsonl",
        &format!("{{\"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"main-{main}\", \"why\": \"main\", \"units\": [\"rust/lib.rs (both changed)\"], \"attempt\": \"{attempt}\"}}\n"),
    );
    put(
        &common_of(&root),
        "karo-lane/lane.jsonl",
        &format!("{{\"event\": \"take-main\", \"main\": \"{main}\", \"conflict\": [\"rust/lib.rs\"], \"repair\": \"r1\"}}\n"),
    );
    let door = dir.join("keep-door");
    let args = dir.join("keep-args");
    write_executable(
        &door,
        &format!(
            "#!/bin/sh\necho \"$@\" > {}\necho rust/lib.rs\nexit 3\n",
            args.display()
        ),
    );
    let e = Env {
        land: vec![door.to_string_lossy().into_owned(), "land".to_owned()],
        ..env(&dir)
    };
    let r = run(
        &words(&["r1", "main", "fix", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = root.with_file_name("b1");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert_eq!(
        std::fs::read_to_string(&args).unwrap(),
        format!("land --keep merge {main}\n")
    );
    let line = format!("REPAIR r1 (batch main-{main}, integrate: main not taken): your tree stands at staging's tip, origin/main {} merged in uncommitted - resolve what stands unmerged, `git add` it, make it green; your hand-in is the merge. Read first: the merge {attempt}; in conflict: rust/lib.rs (both changed)\n", &main[..10]);
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    assert!(!r.stdout.contains("SPECIFY_FEATURE"), "{}", r.stdout);
    // a repair has no page of its own: its lines and `make decide` say what only it needs
    assert!(r.stdout.contains("common.md, fix.md. Scratch:"));
    assert!(!r.stdout.contains("plan-section"), "{}", r.stdout);
    assert!(
        r.stdout.contains("`make builder-done T=r1 F=main MSG="),
        "{}",
        r.stdout
    );
    assert!(
        r.stderr
            .contains("left unmerged for the builder: rust/lib.rs"),
        "{}",
        r.stderr
    );
    assert_eq!(pool_of(&root)[0].holder(), "main r1");
    let n = real_length(&r.stdout, &dir);
    assert!(n < 2000, "{n}");
    // its end, as the land crate's hand-in keeps it: the entry answered, `base` staged, no done ref, no `handed_in`
    let f = crate::builder_done::found(
        &words(&["r1", "main"]),
        &root,
        Words::plain("main r1: the merge", ""),
    )
    .ok()
    .unwrap();
    let kept = f.integrated(&"c".repeat(40), "refs/heads/staging");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let said = format!("builder-done: {} committed as cccccccccc (\"main r1: the merge\"), the integrate repair's commit: refs/heads/staging moved onto it - no done ref, no hand-in for the lane to batch\n", tree.display());
    assert!(kept.stdout.starts_with(&said), "{}", kept.stdout);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let done = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    let answers = done.ends_with("\"repair_of\":\"r1\",\"base\":\"staged\"}");
    assert!(answers && !done.contains("handed_in"), "{done}");
    let refs = ["for-each-ref", "--format=%(refname)", "refs/karo/done"];
    assert_eq!(git(&root, &refs), "");
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
}

// A revert that cannot be made, as the other staged entries are built from it.
fn revert_repair() -> Repair {
    Repair {
        id: "r3".to_owned(),
        kind: "integrate".to_owned(),
        batch: "9001-4".to_owned(),
        why: "revert".to_owned(),
        attempt: "git revert --no-commit of x on staging".to_owned(),
        units: vec!["rust/lib.rs".to_owned()],
        changes: vec!["c".repeat(40)],
        ..Repair::default()
    }
}

// The other staged entries' lines and handouts - a revert that cannot be made, a red merge of main, a `with` entry's carry back.
#[test]
fn the_other_staged_repairs_are_lined_and_taken_as_filed() {
    // the tree is looked for in a described world, which holds none there
    let (_told, _) = world("brief-staged-lines");
    let revert = revert_repair();
    assert_eq!(super::super::repair_line(&revert, std::path::Path::new("/nowhere")), format!("REPAIR r3 (batch 9001-4, integrate: revert cannot be made): your tree stands at staging's tip, {} reverted uncommitted, the record put back - resolve what stands unmerged, `git add` it, make it green. Read first: the revert git revert --no-commit of x on staging; in conflict: rust/lib.rs", "c".repeat(10)));
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", Some(&revert), true),
        words(&[
            "take",
            "T01",
            "9001",
            "at=refs/heads/staging",
            &format!("keep=revert:{}", "c".repeat(40))
        ])
    );
    let red = Repair {
        why: "main".to_owned(),
        attempt: "/l/main-1.log".to_owned(),
        units: vec!["rust/x test".to_owned()],
        ..revert.clone()
    };
    assert!(super::super::repair_line(&red, std::path::Path::new("/nowhere")).starts_with("REPAIR r3 (batch 9001-4, integrate: red merge of main): your tree stands at staging's tip, which holds the merge - fix the red on top. Read first: the gate's output /l/main-1.log"));
    assert_eq!(
        super::super::take(&ask_of("r3"), "main", Some(&red), true),
        words(&["take", "r3", "main", "at=refs/heads/staging"])
    );
    // an ended batch's stopped carry stands at staging with the kept fix-up picked onto it, its conflict kept
    let ended = Repair {
        why: "ended".to_owned(),
        batch: "ended-lane-9".to_owned(),
        attempt: "refs/karo/fixup-carry/lane-9".to_owned(),
        units: vec!["its carry onto staging stops in conflict on rust/a.rs".to_owned()],
        ..revert.clone()
    };
    assert_eq!(super::super::repair_line(&ended, std::path::Path::new("/nowhere")), format!("REPAIR r3 (batch ended-lane-9, integrate: an ended batch's fix-up not carried): your tree stands at staging's tip, the fix-up {} applied uncommitted - resolve what stands unmerged, `git add` it, make it green; your hand-in is the carry. Read first: the ended batch's fix-up kept at refs/karo/fixup-carry/lane-9 ({}): its carry onto staging stops in conflict on rust/a.rs", "c".repeat(10), "c".repeat(10)));
    assert_eq!(
        super::super::take(&ask_of("r3"), "main", Some(&ended), true),
        words(&[
            "take",
            "r3",
            "main",
            "at=refs/heads/staging",
            &format!("keep=pick:{}", "c".repeat(40))
        ])
    );
    let with = Repair {
        why: "with".to_owned(),
        ..revert
    };
    assert!(super::super::repair_line(&with, std::path::Path::new("/nowhere")).contains("(batch 9001-4, integrate: carried back, it stops): the lane ejected cccccccccc, applied in your tree uncommitted"));
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", Some(&with), true),
        words(&["take", "T01", "9001", "conflict-kept"])
    );
    // a red repair's ejected changes are picked onto `staging` where the clone has it, and built on at the start elsewhere
    let fix = Repair {
        kind: "fix".to_owned(),
        why: "red".to_owned(),
        changes: vec!["c".repeat(40), "d".repeat(40)],
        ..with
    };
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", Some(&fix), true),
        words(&[
            "take",
            "T01",
            "9001",
            "at=refs/heads/staging",
            &format!("keep=pick:{},{}", "c".repeat(40), "d".repeat(40))
        ])
    );
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", Some(&fix), false),
        words(&["take", "T01", "9001"])
    );
    // a brief that is no repair keeps its task's own done commit's conflict for its builder, a measurement's too
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", None, true),
        words(&["take", "T01", "9001", "conflict-kept"])
    );
    let measured = super::super::Ask {
        kind: "measurement",
        ..ask_of("T01")
    };
    assert_eq!(
        super::super::take(&measured, "9001", None, false),
        words(&["take", "T01", "9001", "conflict-kept"])
    );
}

// A fix-up whose every red is a crate's lint or format runs `make lint-fix` (clippy's fixes, the format, the strict lint), not
// `make crate-checks` - the lane keeps its tests and coverage across such a fix-up - while any other red among them, a coverage
// gap, a review finding or a first-pass refusal, keeps the crate checks.
// Asserts CHECK_RUN_AT_LATEST_STAGE.lint_at_validation.
#[test]
fn a_lint_only_fix_up_runs_the_lint_and_format_not_the_crate_checks() {
    let (dir, root) = world("brief-fixup-lint");
    let at = |units: &[&str], refused: &str| {
        let r = Repair {
            kind: "fixup".to_owned(),
            units: units.iter().map(|&u| u.to_owned()).collect(),
            refused: refused.to_owned(),
            ..Repair::default()
        };
        let ask = super::super::Ask {
            kind: "fixup",
            crates: "rust/x rust/y",
            ..ask_of("9001:T01")
        };
        let tree = root.with_file_name("b1");
        super::super::block(
            &ask,
            ("9001", "9001-x"),
            &tree,
            (&dir, &dir.join("h.md"), None),
            (Some(&r), "", false, &[]),
        )
    };
    let wait =
        " Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.\n";
    let lint = format!("\nCHECKS (lint and format reds only): `make lint-fix CRATE=\"rust/x rust/y\"` - clippy's fixes, the format, the strict lint; exit 0 is clean. Tests and coverage are kept across a lint fix-up (468 T19): run neither.{wait}");
    let full = "\nCHECKS: `make crate-checks CRATE=\"rust/x rust/y\"` - lint-fix, test, then COVERAGE, to the first red. Long runs: repeat `timeout 170 make ...` till done, no turn end.\n".to_string();
    let linted = at(&["rust/x lint", "rust/y format"], "");
    assert!(linted.contains(&lint), "{linted}");
    assert!(!linted.contains("crate-checks"), "{linted}");
    assert!(linted.contains("long functions split by step"));
    assert!(real_length(&linted, &dir) < 2000);
    for mixed in [
        at(&["rust/x lint", "rust/x/src/f1.rs cover-run"], ""),
        at(&["rust/x lint", "review f3 prose"], ""),
        at(&["rust/x lint"], "a row"),
        at(&[], ""),
    ] {
        assert!(mixed.contains(&full), "{mixed}");
    }
}

// A fix-up's head start names each fix-up the lane's end carried onto staging that its batch lacks - none of its own batch's, none
// whose copy the batch already holds - taken first, then the red run again before anything is fixed.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.standing_fixup_taken_first.
#[test]
fn a_fix_up_takes_first_each_fix_up_carried_onto_staging_that_its_batch_lacks() {
    let (_dir, root) = world("brief-fixup-carried");
    let empty = |subject: &str, parent: &str| {
        let tree = git(&root, &["rev-parse", "HEAD^{tree}"]);
        git(&root, &["commit-tree", &tree, "-p", parent, "-m", subject])
    };
    let cut = git(&root, &["rev-parse", "HEAD"]);
    let other = "lane-end: batch lane-529's fix-up r557 (9687fe3abc) carried onto staging - 485 r557: lints mended";
    let held =
        "lane-end: batch lane-500's fix-up r400 (1111111111) carried onto staging - an older one";
    let own = "lane-end: batch lane-530's fix-up r556 (2222222222) carried onto staging - its own";
    let at = empty(held, &cut);
    let on = [held, "a hand-in", other, own]
        .iter()
        .fold(cut, |tip, s| empty(s, &tip));
    let r = Repair {
        kind: "fixup".to_owned(),
        batch: "lane-530".to_owned(),
        at: at.clone(),
        ..Repair::default()
    };
    // no staging: nothing to take
    assert_eq!(super::super::repair_lines::carried_first(&root, &r), "");
    git(&root, &["update-ref", "refs/heads/staging", &on]);
    let copy = git(&root, &["rev-parse", "refs/heads/staging~1"]);
    assert_eq!(
        super::super::repair_lines::carried_first(&root, &r),
        format!("HEAD START, first: `git cherry-pick -n {copy}` - lane-end: batch lane-529's fix-up r557 (9687fe3abc) carried onto staging, which this batch lacks.\nThen run the red again BEFORE fixing anything: fix only what still stands, never a red those took.\n")
    );
}

// A fix-up its own builder merged into staging is named by the fix, the merge's second parent, and not by the merge, which holds the
// whole batch. Not named: one of the batch's own, one whose fix the batch holds though not the merge, one whose merge it holds copied.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.standing_fixup_taken_first.
#[test]
fn a_fix_up_takes_first_each_fix_up_its_builder_merged_into_staging_that_its_batch_lacks() {
    let (_dir, root) = world("brief-fixup-merged");
    let empty = |subject: &str, parents: &[&str]| {
        let tree = git(&root, &["rev-parse", "HEAD^{tree}"]);
        let mut args = vec!["commit-tree", &tree, "-m", subject];
        args.extend(parents.iter().flat_map(|p| ["-p", *p]));
        git(&root, &args)
    };
    let cut = git(&root, &["rev-parse", "HEAD"]);
    let merge = |id: &str, r: &str| {
        format!("take fix-up: batch lane-{id}'s {r} 1111111111 merged into staging 2222222222")
    };
    let batch = empty("another batch's change", &[&cut]);
    let [lacked, own, landed, copied] =
        ["the fix", "its own", "landed", "copied"].map(|s| empty(s, &[&batch]));
    let at = empty(&merge("503", "r403"), &[&landed]);
    let r = Repair {
        kind: "fixup".to_owned(),
        batch: "lane-530".to_owned(),
        at,
        ..Repair::default()
    };
    let subject = format!("{}, its conflict resolved", merge("501", "r401"));
    let on = [
        (subject.clone(), &lacked),
        (merge("530", "r400"), &own),
        (merge("502", "r402"), &landed),
        (merge("503", "r403"), &copied),
    ]
    .iter()
    .fold(cut, |tip, (s, fix)| empty(s, &[&tip, fix]));
    // the same merge made again, and one copied as a commit of one parent
    let on = empty(&subject, &[&on, &lacked]);
    let on = empty(&merge("504", "r404"), &[&on]);
    git(&root, &["update-ref", "refs/heads/staging", &on]);
    assert_eq!(
        super::super::repair_lines::carried_first(&root, &r),
        format!("HEAD START, first: `git cherry-pick -n {lacked}` - {subject}, which this batch lacks.\nThen run the red again BEFORE fixing anything: fix only what still stands, never a red those took.\n")
    );
}

// An eject whose stacked revert reached past its files - nothing reverted, nothing kept, the red fixed on top.
#[test]
fn a_revert_too_wide_is_lined_as_a_fix_on_top_and_taken_at_staging() {
    let on_top = Repair {
        why: "on-top".to_owned(),
        attempt: "/l/check-1.log (red red); nothing reverted: fix the red on top of staging"
            .to_owned(),
        units: vec!["rust/x test".to_owned()],
        ..revert_repair()
    };
    assert_eq!(super::super::repair_line(&on_top, std::path::Path::new("/nowhere")), "REPAIR r3 (batch 9001-4, integrate: revert too wide, nothing reverted): your tree stands at staging's tip, which holds the change - fix its red on top, green; your hand-in is ONE commit there. Read first: the gate's output /l/check-1.log (red red); nothing reverted: fix the red on top of staging");
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", Some(&on_top), true),
        words(&["take", "T01", "9001", "at=refs/heads/staging"])
    );
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
// Catches the ruling's repair of a change nothing reverted briefed as one ejected, and its change applied onto a `staging` that holds it.
#[test]
fn a_ruling_s_repair_of_a_change_left_standing_is_lined_as_on_top_and_applies_nothing() {
    let ruled = Repair {
        why: "arbiter".to_owned(),
        units: vec!["continue: fix the test".to_owned()],
        attempt: "ask:lane-9001-T01".to_owned(),
        ruling: "a.jsonl line 1".to_owned(),
        attempts: vec!["/c/1.log".to_owned()],
        clone: "/c".to_owned(),
        ..revert_repair()
    };
    assert_eq!(super::super::repair_line(&ruled, std::path::Path::new("/nowhere")), "REPAIR r3 (batch 9001-4, integrate: ruled by the round arbiter, nothing reverted): your tree stands at staging's tip, which holds the change - do what the ruling asks on top, green; your hand-in is ONE commit there. Read first: the ruling of ask:lane-9001-T01 and the red attempts, in /c: a.jsonl line 1, 1.log");
    assert_eq!(
        super::super::take(&ask_of("T01"), "9001", Some(&ruled), true),
        words(&["take", "T01", "9001", "at=refs/heads/staging"])
    );
}

// Catches a batch's red suites left past the four reds the line names, behind its many lint and cover ones.
#[test]
fn a_fix_up_s_line_names_its_red_suites_and_unread_phases_first() {
    let units = [
        "a lint",
        "b lint",
        "c lint",
        "hooks g.sh.5 (log /c/x.log)",
        "phase static unread: x",
        "d lint",
    ];
    let shown = super::super::repair_lines::shown_reds(&units.map(str::to_owned));
    let want = [units[3], units[4], units[0], units[1]];
    assert_eq!(shown, want);
}
