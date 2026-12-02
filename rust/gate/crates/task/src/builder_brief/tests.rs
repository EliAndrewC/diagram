//! `make builder-brief` on a real repository and its pool (feature 451 T334): each sizing refusal before any tree is taken, the block
//! of each kind with its marker and its STOP POINT line, shorter than the prefix guard's block, and the pool's refusals passed on.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;
use l7r_shared::builder_brief::{parse, Marker};
use l7r_shared::builder_pool;
use l7r_shared::builder_queue::repairs::Repair;

use super::{run, task_line};
use crate::builder_tree::Env;
use crate::tests::{repo, root_of};

const TASKS: &str = "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n      research: rendering\n- [ ] T02 holds: a guard refuses a hand dispatch, printing the command\n- [ ] T03 the second open one\n- [ ] T04 the third open one\n- [x] T09 done\n";

/// 462 T599: the criterion a builder picks its work's shape by (the GM 2026-11-29), and the coordinator's optional hint (SWEEP=1).
const SHAPE: &str = "SHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run; a bug or new behavior: red-first, then test as you go; both: settle the uncertain part, then sweep.\n";
const HINT: &str = "Hint: this task reads as a sweep (the code may overrule it).\n";

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn env(dir: &Path) -> Env {
    Env {
        cache: dir.join("cache"),
        cap: 1,
        builders: 3,
        now: "2026-11-26T12:00:00Z".to_owned(),
        lock_tries: 1,
        discard: String::new(),
        reason: String::new(),
        guard_secs: "5".to_owned(),
        prewarm: false,
        sampler: Vec::new(),
        lane_tree: String::new(),
        apply: Vec::new(),
        origin: false,
        staged: false,
        develop: false,
        land: Vec::new(),
        knobs: String::new(),
        sched: String::new(),
        tools: dir.join("tools"),
        cgroup: dir.join("cgroup"),
        proc: dir.join("proc"),
    }
}

/// The fixture's clone with a guard wrapper, a Makefile of two targets and three tasks of feature 9001.
fn world(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf) {
    let dir = repo(tag);
    let root = root_of(&dir);
    std::fs::create_dir_all(root.join("scripts/hooks")).unwrap();
    write_executable(
        &root.join("scripts/hooks/l7r-guard.sh"),
        "#!/bin/sh\nexit 0\n",
    );
    put(
        &root,
        "Makefile",
        "X := 1\nbuilder-tree:\n\t@echo\nland: export A = 1\nland:\n",
    );
    put(&root, "specs/9001-x/tasks.md", TASKS);
    put(&root, "specs/9001-x/tasks-done.md", "- [x] T08 archived\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the fixture"]);
    (dir, root)
}

fn pool_of(root: &Path) -> Vec<builder_pool::Tree> {
    builder_pool::read(&root.join(".git"))
}

#[test]
fn a_brief_is_sized_before_any_tree_is_taken() {
    let (dir, root) = world("brief-sizing");
    let e = env(&dir);
    let ask = |a: &[&str]| run(&words(a), &root, &e, "");
    for a in [
        &[][..],
        &["T01"],
        &["T01", "9001"],
        &["", "9001", "fix"],
        &["T01", "", "fix"],
    ] {
        let r = ask(a);
        assert_eq!(r.code, 2);
        assert!(r.stderr.starts_with("usage: make builder-brief T=<task(s)> F=<feature> KIND=fix|measurement|build-half|closing-half"), "{}", r.stderr);
    }
    for (a, said) in [
        (&["T01", "9001", "mechanism-build"][..], "KIND=mechanism-build is none of fix, measurement, build-half, closing-half, fixup\nusage: "),
        (&["T01", "9001", "fix", "0"], "JOBS is a count from 1 to 3\nusage: "),
        (&["T01", "9001", "fix", "many"], "JOBS is a count from 1 to 3\n"),
        (&["T01", "9001", "fix", "4"], "JOBS=4: a brief holds at most 3 jobs"),
        (&["T01", "9001", "fix", "4"], "  make builder-brief T=T01 F=9001 KIND=fix JOBS=3\n  make builder-brief T=T01 F=9001 KIND=fix JOBS=1   (after the first reports"),
        (&["T01", "9001", "measurement"], "sized by the THINGS MEASURED as well as its jobs"),
        (&["T01", "9001", "measurement", "1", "some"], "  make builder-brief T=T01 F=9001 KIND=measurement MEASURES=<n>   (at most 6)\n"),
        (&["T01", "9001", "measurement", "", "15"], "MEASURES=15: a measurement brief measures at most 6 things (a GUESS knob"),
        (&["T01", "9001", "measurement", "", "15"], "  make builder-brief T=T01 F=9001 KIND=measurement MEASURES=6\n  make builder-brief T=T01 F=9001 KIND=measurement MEASURES=9   (the rest"),
        (&["T01", "9999", "fix"], "no specs/9999-* in "),
        (&["T07", "9001", "fix"], "specs/9001-x/tasks.md has no task T07 (make task-add F=9001 TITLE=\"...\" files one)\n"),
        // a bundle is sized as one brief: each task's line read, a mechanism among them still two builders
        (&["T01,T07", "9001", "fix"], "tasks.md has no task T07 ("),
        (&["T01 T02", "9001-x", "fix"], "T02's line names a new mechanism (\"a guard refuses\"), which is TWO builders from the start"),
        (&["T01,T02", "9001", "fix"], "  make builder-brief T=T01,T02 F=9001 KIND=build-half   (builds"),
        (&["T01,T09", "9001", "measurement", "", "7"], "  make builder-brief T=T01,T09 F=9001 KIND=measurement MEASURES=6\n"),
    ] {
        let r = ask(a);
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{a:?}");
        assert!(r.stderr.starts_with("builder-brief: refused - ") && r.stderr.contains(said), "{}", r.stderr);
    }
    // a mechanism briefed as one fix: two builders, named; the build half, and the fix on its escape, are sized
    let one = ask(&["T02", "9001", "fix"]);
    assert_eq!(one.code, 2);
    assert!(one.stderr.contains("T02's line names a new mechanism (\"a guard refuses\"), which is TWO builders from the start"), "{}", one.stderr);
    assert!(one.stderr.contains("  make builder-brief T=T02 F=9001 KIND=build-half   (builds and tests, ends at a handoff)\n  make builder-brief T=T02 F=9001 KIND=closing-half   (after it reports"), "{}", one.stderr);
    assert!(one
        .stderr
        .contains("SIZING_OK=\"<reason, two words or more>\""));
    assert_eq!(
        run(&words(&["T02", "9001", "fix"]), &root, &e, "short").code,
        2
    );
    // nothing above took a tree
    assert!(pool_of(&root).is_empty());
    let outside = dir.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let lost = run(&words(&["T01", "9001", "fix"]), &outside, &e, "");
    assert_eq!(
        (lost.code, lost.stderr.as_str()),
        (2, "builder-brief: not in a git repository\n")
    );
    let escaped = run(
        &words(&["T02", "9001", "fix"]),
        &root,
        &e,
        "the line names the guard it repairs",
    );
    assert_eq!(escaped.code, 0, "{}", escaped.stderr);
    assert!(escaped
        .stderr
        .contains("briefed as one fix on SIZING_OK: the line names the guard it repairs\n"),);
    // the pool's own refusal is this command's: the cap of one is held by T02
    let full = ask(&["T01", "9001", "fix"]);
    assert_eq!((full.code, full.stdout.as_str()), (2, ""));
    assert!(full.stderr.contains("the pool is at its cap of 1"),);
}

/// A block's length as a real brief's would be (462 T600): the fixture's tree, feature and task read as a real pool tree's path,
/// feature directory and task id, each longer than the fixture's (`repo-b1` against `diagram-backlog-t269`, +13 a use, twice; a
/// real develop-to-main fix brief with SWEEP=1 ran to 2,031 characters while the fixture's counted under 2,000). The fixture's
/// temp directory reads as the clones directory: its paths under `TempDir`'s own subdirectory (462 T371) are longer than a
/// real tree's, which is not what the cap is about.
fn real_length(out: &str, dir: &Path) -> usize {
    out.replace(
        &*dir.join("repo-b1").to_string_lossy(),
        "/diagram/.clones/diagram-backlog-t271",
    )
    .replace(&*dir.to_string_lossy(), "/diagram/.clones")
    .replace("9001-x", "462-efficiency-backlog")
    // the scratch prefix names the feature too (473 T05): a real one's id is three digits to the fixture's four
    .replace("9001-t01-", "462-t600-")
    .replace("T01", "T600")
    .replace("t01-", "t600-")
    .chars()
    .count()
}

/// One kind's block asked of [`run`], with what every kind's block holds checked: under the cap, its STOP POINT line, no
/// consult, and its hand-in after what its stop point ends at.
fn checked(dir: &Path, root: &Path, e: &Env, a: &[&str]) -> l7r_gate_core::Reply {
    let r = run(&words(a), root, e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    // shorter than the block `agent-prefix-hooks` refuses a repeat of (its `SHARED`, 2,000 characters), counted as a real brief
    let n = real_length(&r.stdout, dir);
    assert!(n < 2000, "{n}");
    // 472 T22: a builder reads the rules every builder holds and its own kind's part, not the session's whole rules file
    let read = format!(
        "\nRead first: scripts/container/builder/common.md, {}.md.",
        a[2]
    );
    assert!(r.stdout.contains(&read), "{}", r.stdout);
    // `context_cap_hooks/split.rs` knows a code builder by this line
    assert!(r.stdout.lines().any(|l| l.starts_with("STOP POINT (")),);
    // 462 T589: no consult, and no coverage-as-you-go line (coverage is the landing tier's)
    assert!(r.stdout.contains("\nMake no advisor (consult) call.\n"));
    assert!(!r.stdout.contains("as if coverage ran"));
    // 461 T43, T44: every kind hands in itself, through `make builder-done` alone, after what its stop point ends at
    let end = "final message its 3-line headline. Never land or push; never rewrite history.\n";
    assert!(r.stdout.ends_with(end), "{}", r.stdout);
    let after = match a[2] {
        "build-half" => "the handoff written",
        "measurement" => "the record written and review CLEAR",
        _ => "review CLEAR",
    };
    let line = format!(
        "HAND IN last, {after}, your one commit: `make builder-done T={} F=9001 MSG=",
        a[0]
    );
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    r
}

#[test]
fn each_kind_s_block_opens_with_its_marker_and_stays_short() {
    let (dir, root) = world("brief-block");
    let e = env(&dir);
    let tree = dir.join("repo-b1");
    let handoff = root.join(".git/l7r-handoffs/T01-build.md");
    let ask = |a: &[&str]| checked(&dir, &root, &e, a);
    // the hand-in line (461 T43, US2: "A refusal a builder can answer is answered by the builder that has the context")
    let hand_in = "HAND IN last, review CLEAR, your one commit: `make builder-done T=T01 F=9001 MSG=\"<subject>\"` [GUARD=\"<why>\"]. A conflict: resolve, `git add`, rerun; a refusal: answer, rerun, or report a claims one verbatim.\n";
    let marker = |kind: &str, jobs: usize| Marker {
        feature: "9001".to_owned(),
        task: "T01".to_owned(),
        kind: kind.to_owned(),
        jobs,
        tree: tree.clone(),
    };
    let fix = ask(&["T01", "specs/9001-x/", "fix"]);
    assert!(fix.stderr.contains("is NEW and held by 9001 T01: COLD"),);
    assert_eq!(
        fix.stdout.lines().next(),
        Some(marker("fix", 1).line().as_str())
    );
    assert_eq!(parse(&fix.stdout), Some(marker("fix", 1)));
    let t = tree.display();
    for words in [
        "\nBlocks: none\n".to_owned(),
        format!("Tree (held for T01): {t} - `cd` into it in every command, work ONLY there, make or remove no worktree. `export SPECIFY_FEATURE=9001-x SPECIFY_FEATURE_DIRECTORY=specs/9001-x`\n"),
        "Read first: scripts/container/builder/common.md, fix.md. Prefix scratch files `9001-t01-`.\n".to_owned(),
        // 451 T502: the block names the plan read (T501), so a builder takes it without opening the rules file
        "Read plan sections by `make plan-section T=T01` only, never grep, sed or Read plan.md or plan-done.md.\n".to_owned(),
        "STOP POINT (fix): the work as SHAPE says - red-first for a bug or behavior, the old code's failing counts reported - then the plan section, `make decide`, the plan review (`make plan-delta F=9001`) and `make claims-triage`; you dispatch no claims-triage or impl-drift agent.\n".to_owned(),
        "CHECKS, first tier only: `make builder-checks CRATE=\"<the crates you changed>\"` and `make guard-messages SUITE=<guard changed>`; closing-checks, static, hooks-test, coverage: the landing tier's (a batch gate's coverage repair: `make crate-checks`). Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.\n".to_owned(),
        format!("{SHAPE}Make no advisor (consult) call.\n"),
        "FILE what you find and leave: `make task-add F=9001 TITLE=\"<title, paths, figures>\"`.\n".to_owned(),
        // 464 T104: the full report to a file, the final message its three-line headline
        "REPORT to <git common dir>/l7r-reports/9001-T01.md as scripts/container/builder-report-format.md says; final message its 3-line headline.".to_owned(),
        hand_in.to_owned(),
    ] {
        assert!(fix.stdout.contains(&words), "{words}\n{}", fix.stdout);
    }
    assert!(!fix.stdout.contains("ORDER:") && !fix.stdout.contains("LOADS"));
    // the tree the task already holds, every option given
    let build = ask(&[
        "T01",
        "9001",
        "build-half",
        "3",
        "",
        "rust/guard rust/gate/crates/task",
        "9001 T02",
        "1",
    ]);
    assert!(build.stderr.contains("9001 T01 already holds it"),);
    assert_eq!(parse(&build.stdout), Some(marker("build-half", 3)));
    for words in [
        "\nBlocks: 9001 T02\n".to_owned(),
        "ORDER: the 3 jobs in order; short of room, finish one, stop, report the rest.\n".to_owned(),
        "This task LOADS the machine: it runs ALONE in its batch, bounded.\n".to_owned(),
        format!("STOP POINT (build half): build and test red-first; END by about 200k at a handoff, {}:", handoff.display()),
        "No plan section, `make decide`, plan review or claims step.\n".to_owned(),
        "`make builder-checks CRATE=\"rust/guard rust/gate/crates/task\"`".to_owned(),
        SHAPE.to_owned(),
    ] {
        assert!(build.stdout.contains(&words), "{words}\n{}", build.stdout);
    }
    // the closing half reads the handoff first, and is told when none is written yet
    let early = ask(&["T01", "9001", "closing-half", "", "", "rust/guard"]);
    assert!(early.stderr.contains(&format!(
        "NOTE - the build half's handoff {} is not written yet",
        handoff.display()
    )),);
    put(&root, ".git/l7r-handoffs/T01-build.md", "built\n");
    let closing = ask(&["T01", "9001", "closing-half", "", "", "rust/guard"]);
    assert!(!closing.stderr.contains("NOTE"), "{}", closing.stderr);
    assert!(closing.stdout.contains(&format!("STOP POINT (closing half): read {} first. Then the tests it lists as owed, the plan section,", handoff.display())), "{}", closing.stdout);
    assert!(closing.stdout.contains(hand_in), "{}", closing.stdout);
    // TWO TIERS (451 T308): the closing half runs the first tier like every kind, and no coverage - the second tier's alone
    // ...its exception, a batch gate's coverage repair, a fix's alone (461 T44)
    assert!(closing.stdout.contains("CHECKS, first tier only: `make builder-checks CRATE=\"rust/guard\"` and `make guard-messages SUITE=<guard changed>`; closing-checks, static, hooks-test, coverage: the landing tier's. Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.\n"), "{}", closing.stdout);
    let was = ["real coverage", "(tests, lint, format, coverage)"];
    assert!(!was.iter().any(|w| closing.stdout.contains(w)));
    // a measurement changes no source and is told of no test; its section reviewed before it hands in, as the tick asks (461 T75)
    let measured = ask(&["T01", "9001", "measurement", "2", "6"]);
    assert_eq!(parse(&measured.stdout), Some(marker("measurement", 2)));
    assert!(measured.stdout.contains("STOP POINT (measurement, 6 things): change NO source file. Write the record (commands, figures, units) under dev/measurements/ and file each lever you price; then the plan section (the record's figures its Approach), `make decide` and the plan review (`make plan-delta F=9001`).\nCHECKS: none.\nTOOLS first: `make task-time`, "), "{}", measured.stdout);
    assert!(measured.stdout.contains("earlier scripts for its question: none matched its line. A repeat analysis becomes a `measure` subcommand (rust/gate/crates/measure/), never a copied script.\nMake no advisor (consult) call.\nHAND IN last, the record written and review CLEAR, your one commit: `make builder-done T=T01 F=9001 MSG="), "{}", measured.stdout);
    // 461 T210: the earlier records' scripts for its question, named by the words they share with its line, the block under its cap
    for rel in [
        "dev/measurements/2026-11-28/451-t9999-quoted-path-reader/t9999-misreads-census.py",
        "dev/measurements/2026-11-29/462-t9998-quoted-path-reader/t9998-reader-history.py",
        "dev/measurements/2026-11-27/462-t9997-quoted-path-reader/t9997-reader-report.sh",
    ] {
        put(&root, rel, "");
    }
    let named = checked(&dir, &root, &e, &["T01", "9001", "measurement", "", "6"]);
    let scripts = "earlier scripts for its question: dev/measurements/2026-11-28/451-t9999-quoted-path-reader/t9999-misreads-census.py, dev/measurements/2026-11-29/462-t9998-quoted-path-reader/t9998-reader-history.py, dev/measurements/2026-11-27/462-t9997-quoted-path-reader/t9997-reader-report.sh.";
    assert!(named.stdout.contains(scripts), "{}", named.stdout);
    // no other kind is told of them
    assert!(
        !closing.stdout.contains("TOOLS first"),
        "{}",
        closing.stdout
    );
    let gone = ["no plan section", "claims-triage", "as if coverage ran"];
    assert!(!gone.iter().any(|w| measured.stdout.contains(w)));
}

#[test]
fn a_task_s_line_is_found_open_or_archived() {
    let all = "# Tasks\n- [ ] T1 one\n  - [x] T2 two\n- [ ] T10 ten\nT3 loose\n- [\n";
    assert_eq!(task_line(all, "T2").as_deref(), Some("  - [x] T2 two"));
    assert_eq!(task_line(all, "T10").as_deref(), Some("- [ ] T10 ten"));
    assert_eq!((task_line(all, "T3"), task_line(all, "T")), (None, None));
}

#[test]
fn a_feature_is_found_by_its_number_and_an_archived_task_by_its_line() {
    let (dir, root) = world("brief-feature");
    let e = env(&dir);
    // a file named like a feature, and a feature directory that is the number alone
    put(&root, "specs/9002-notes", "a file\n");
    put(&root, "specs/9003/tasks.md", "- [ ] T01 the only one\n");
    let file = run(&words(&["T01", "9002", "fix"]), &root, &e, "");
    assert!(file.stderr.contains("no specs/9002-* in "),);
    let bare = run(&words(&["T01", "9003", "fix"]), &root, &e, "");
    assert_eq!(bare.code, 0, "{}", bare.stderr);
    assert!(bare
        .stdout
        .contains("SPECIFY_FEATURE=9003 SPECIFY_FEATURE_DIRECTORY=specs/9003`"));
    // an archived task still has a line, but is ticked: refused before the pool is asked (470 T26)
    let done = run(&words(&["T08", "9001", "fix"]), &root, &e, "");
    assert!(
        done.stderr.contains("refused - T08 is ticked"),
        "{}",
        done.stderr
    );
    // the binary's verb
    let said = crate::cli("builder-brief", &[], &root);
    assert!(said.stderr.starts_with("usage: make builder-brief"));
}

#[test]
fn a_bundle_is_briefed_as_one_builder_on_the_tree_held_for_it() {
    let (dir, root) = world("brief-bundle");
    let mut e = env(&dir);
    e.cap = 2;
    let tree = dir.join("repo-b1");
    // spaces or commas between the tasks: the marker names them joined by commas, the pool holds the tree for both
    let both = run(&words(&["T01 T03", "9001", "build-half"]), &root, &e, "");
    assert_eq!(both.code, 0, "{}", both.stderr);
    let marker = parse(&both.stdout).unwrap();
    assert_eq!((marker.task.as_str(), &marker.tree), ("T01,T03", &tree));
    assert_eq!(pool_of(&root)[0].tasks, ["T01", "T03"]);
    let handoff = root.join(".git/l7r-handoffs/T01-T03-build.md");
    for words in [
        "Tree (held for T01,T03): ".to_owned(),
        // 473 T05, 470 T24: the feature too, so 471 T01's and 473 T01's builders never share a file
        "Prefix scratch files `9001-t01-`.\n".to_owned(),
        format!("END by about 200k at a handoff, {}:", handoff.display()),
    ] {
        assert!(both.stdout.contains(&words), "{words}\n{}", both.stdout);
    }
    // the bundle again, and one task of it alone, are handed the tree they hold
    for t in ["T03,T01", "T03"] {
        let again = run(&words(&[t, "9001", "closing-half"]), &root, &e, "");
        assert_eq!(again.code, 0, "{}", again.stderr);
        assert_eq!(parse(&again.stdout).map(|m| m.tree), Some(tree.clone()));
    }
    // a task the hold does not name, bundled with one it does: the pool would hand the held tree out, and the guard refuse its block
    let wider = run(&words(&["T01,T04", "9001", "fix"]), &root, &e, "");
    assert_eq!((wider.code, wider.stdout.as_str()), (2, ""));
    let said = format!("builder-brief: refused - {} is held by 9001 T01,T03, which does not hold T04: a bundle is one hold, taken whole. Brief what holds it, and T04 in a tree of its own:\n  make builder-brief T=T01,T03 F=9001 KIND=fix\n  make builder-brief T=T04 F=9001 KIND=fix\n", tree.display());
    assert_eq!(wider.stderr, said);
    assert_eq!(pool_of(&root).len(), 1);
}

/// 470 T26: a TICKED TASK IS REFUSED before any tree is taken, open in tasks.md or archived, alone or in a bundle - the pool
/// counts a tree held only by ticked tasks free at the next handout, so its builder's edits would go to the next builder's reset (the
/// session briefed integrate repair r122's fix as 468 T49, ticked, and t269 went to 473 T09 minutes later). The refusal names the
/// lane repair's route and the filing of new work.
#[test]
fn a_ticked_task_is_refused_before_any_tree_is_taken_naming_the_repair_route() {
    let (dir, root) = world("brief-ticked");
    let mut e = env(&dir);
    e.cap = 2;
    let said = |t: &str| {
        format!("builder-brief: refused - {t} is ticked: a tree held only by ticked tasks is free at the pool's next handout, so another builder's take would reset this one's edits (470 T26). A lane repair is briefed for its entry: make builder-next prints its command whole, with REPAIR=<r<n>>. New work on a landed task is filed first: make task-add F=9001 TITLE=\"...\", then brief that task\n")
    };
    for (t, ticked) in [
        ("T09", "T09"),
        ("T08", "T08"),
        ("T01,T09", "T09"),
        ("T08 T09", "T08, T09"),
    ] {
        let r = run(&words(&[t, "9001", "fix"]), &root, &e, "");
        assert_eq!((r.code, r.stdout.as_str(), r.stderr), (2, "", said(ticked)));
    }
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // an open task is briefed as before
    let open = run(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(open.code, 0, "{}", open.stderr);
}

/// THE ENTRY A BUILDER SERVES IS NAMED (451 T313's review, round 1, the T416 case): `ENTRY=` is written on a `brief` line of the
/// pool's log beside the take, a successor briefed by hand without it inherits the entry its tree was briefed for, and `make
/// builder-done` writes that entry on its `done` line; a word that is no entry's number is refused before any tree is taken.
#[test]
fn the_entry_a_brief_serves_is_on_the_log_and_on_its_done_line() {
    let (dir, root) = world("brief-entry");
    let e = env(&dir);
    let at = |entry: &str| words(&["T01", "9001", "closing-half", "", "", "", "", "", entry]);
    let bad = run(&at("two"), &root, &e, "");
    assert_eq!(bad.code, 2);
    assert!(
        bad.stderr.contains("ENTRY=two is no entry's number"),
        "{}",
        bad.stderr
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    let took = run(&at("2"), &root, &e, "");
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = dir.join("repo-b1");
    let log = || std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let brief = format!("{{\"utc\":\"2026-11-26T12:00:00Z\",\"event\":\"brief\",\"tree\":\"{}\",\"detail\":\"9001 T01\",\"kind\":\"closing-half\",\"entry\":2,\"reuse\":\"fresh\"}}", tree.display());
    assert!(log().contains(&brief), "{}", log());
    // the successor at its cap, briefed by hand with no ENTRY=: its brief line names none, and its done line still names 2
    let again = run(&at(""), &root, &e, "");
    assert_eq!(again.code, 0, "{}", again.stderr);
    put(&tree, "notes/a.md", "one\n");
    let done = crate::builder_done::run(
        &words(&["T01", "9001"]),
        &root,
        &e,
        "9001 T01: the closing half",
        "",
    );
    assert_eq!(done.code, 0, "{}", done.stderr);
    let last = log()
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap()
        .to_owned();
    assert!(last.contains("\"entry\":2"), "{last}");
    // the next take of the tree, briefed for no entry at all: its done line names none (T01's entry is not inherited past the
    // take), and the count reads it, as before
    let plain = run(
        &words(&["T02", "9001", "build-half", "", "", "", "", "", ""]),
        &root,
        &e,
        "",
    );
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    put(&tree, "notes/b.md", "two\n");
    let done = crate::builder_done::run(&words(&["T02", "9001"]), &root, &e, "9001 T02: plain", "");
    assert_eq!(done.code, 0, "{}", done.stderr);
    let last = log()
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap()
        .to_owned();
    assert!(!last.contains("\"entry\""), "{last}");
}

/// 461 T95: an integrate entry's REPAIR line says how the lane could not land it - its push, its carry - and its several changes
/// stand one over the other, handed in as one commit (T96).
#[test]
fn an_integrate_repair_s_line_names_its_push_or_its_carry() {
    let r = Repair {
        id: "r5".to_owned(),
        kind: "integrate".to_owned(),
        batch: "9001-2".to_owned(),
        why: "push".to_owned(),
        attempt: "/l/9001-2-2.log".to_owned(),
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..Repair::default()
    };
    let said = super::repair_line(&r, std::path::Path::new("/nowhere"));
    let push = format!("REPAIR r5 (batch 9001-2, integrate: push failed twice): the lane ejected {} {}, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - resolve what stands unmerged, `git add` it, make it green. Read first: the push's output /l/9001-2-2.log", "a".repeat(10), "b".repeat(10));
    assert_eq!(said, push);
    let carry = Repair {
        why: "carry".to_owned(),
        ..r
    };
    let said = super::repair_line(&carry, std::path::Path::new("/nowhere"));
    assert!(said.contains("(batch 9001-2, integrate: carry failed): "));
    assert!(said.ends_with("Read first: the carry's log /l/9001-2-2.log"));
}

/// 464 T103: a develop red's ONE repair names every change ejected for it, and its builder fixes the cause, not their code.
#[test]
fn a_develop_red_s_line_names_every_change_and_fixes_the_cause() {
    let r = Repair {
        id: "r6".to_owned(),
        kind: "fix".to_owned(),
        batch: "check-192".to_owned(),
        why: "develop".to_owned(),
        attempt: "/l/check-192.log".to_owned(),
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..Repair::default()
    };
    let said = super::repair_line(&r, std::path::Path::new("/nowhere"));
    let line = format!("REPAIR r6 (batch check-192, develop red): the lane ejected {} {}, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - the same red stands on develop alone: fix ITS cause, none of their own code. Read first: the gate's output /l/check-192.log", "a".repeat(10), "b".repeat(10));
    assert_eq!(said, line);
}

/// 461 T155: a red batch's ONE fix-up is briefed for the lane's entry alone (`KIND=fixup REPAIR=`), as filed - its tasks every
/// task of the batch, another feature's qualified, whose lines are not read; its tree handed out AT the batch's ref; its block
/// naming where it stands, what is red, the coverage run it owes and the hand-in that makes its one commit. Its done is kept with
/// the entry it answers and no done ref: the tasks' refs are the batch's own changes.
#[test]
fn a_batch_s_fix_up_is_briefed_at_its_ref_and_kept_with_no_done_ref() {
    let (dir, root) = world("brief-fixup");
    let e = env(&dir);
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "as carried"],
    );
    let at = "refs/l7r/batch/9001-1";
    git(&root, &["update-ref", at, &base]);
    let units: Vec<String> = (1..=6)
        .map(|n| format!("\"rust/x/src/f{n}.rs cover-run\""))
        .collect();
    put(
        &root,
        ".git/l7r-lane/repairs.jsonl",
        &format!("{{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T01\", \"9002:T07\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [{}], \"attempt\": \"/l/9001-1-1.log\"}}\n", units.join(", ")),
    );
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\", \"bbb\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"n\": 1, \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\", \"bbb\"]}}\n"),
    );
    let tasks = "9001:T01,9002:T07";
    // 462 T588: a fix-up's builder is fresh whatever builder-reuse says (461 T16)
    put(
        &root,
        l7r_shared::switches::FILE,
        &serde_json::json!({"builder-reuse": {"state": "warm"}, "review-tier": {"state": "builder"}}).to_string(),
    );
    let ask = |repair: &str| {
        let a = [tasks, "9001", "fixup", "", "", "rust/x", "", "", "", repair];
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
    let tree = dir.join("repo-b1");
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
        "\nCHECKS: `make crate-checks CRATE=\"rust/x\"` - test, lint, format and COVERAGE, each crate clean. Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.\n"
    ));
    let hand = format!("\nHAND IN last, every check clean: `make builder-done T={tasks} F=9001 MSG=\"<subject>\"` [GUARD=\"<why>\"] makes your ONE commit, its parent the batch's base, and moves {at} onto it");
    assert!(r.stdout.contains(&hand), "{}", r.stdout);
    assert!(r.stdout.contains("Read first: scripts/container/builder/common.md, fixup.md. Prefix scratch files `9001-t01-`."));
    assert!(!r.stdout.contains("plan-section"), "{}", r.stdout);
    assert!(r.stdout.contains("\nMake no advisor (consult) call.\n"));
    assert!(!r.stdout.contains("as if coverage ran"));
    let n = real_length(&r.stdout, &dir);
    assert!(n < 2000, "{n}");
    // 468 T60: no fold, no head start
    assert!(!r.stdout.contains("HEAD START"), "{}", r.stdout);
    // the hold is the entry's tasks, and the brief's line names the entry
    assert_eq!(pool_of(&root)[0].tasks, ["9001:T01", "9002:T07"]);
    let log = || std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(log().contains("\"kind\":\"fixup\",\"repair\":\"r1\",\"reuse\":\"fresh\""));
    assert!(!r.stderr.contains("builder-reuse is warm"), "{}", r.stderr);
    // its end, as the hand-in keeps it
    put(&tree, "notes/a.md", "a test\n");
    let f = crate::builder_done::found(&words(&[tasks, "9001"]), &root, "the fix-up", "")
        .ok()
        .unwrap();
    assert_eq!(f.repair().as_deref(), Some("r1"));
    assert_eq!(f.common(), root.join(".git"));
    assert_eq!(f.unfit(), None);
    let kept = f.fixed(&"c".repeat(40), at);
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
            &["for-each-ref", "--format=%(refname)", "refs/l7r/done"]
        ),
        ""
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
}

/// 461 T155, 468 T60: a fix-up's RED line names every red where they are few, and each superseded fix-up folded into it names
/// its pick on a line of its own.
#[test]
fn a_fix_up_s_red_line_names_few_reds_whole_and_each_folded_pick() {
    // few reds: every one named, none counted
    let few = Repair {
        kind: "fixup".to_owned(),
        units: vec!["rust/x lint".to_owned()],
        ..Repair::default()
    };
    assert!(super::repair_line(&few, std::path::Path::new("/nowhere"))
        .contains("RED: rust/x lint. Read first: "));
    // 468 T60: a superseded fix-up folded in names its pick, each on a line of its own
    let folded = |repair: &str, batch: &str, commit: &str| {
        l7r_shared::builder_queue::repairs::folded::Folded {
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
    let said = super::repair_line(&head, std::path::Path::new("/nowhere"));
    assert!(said.ends_with("\nHEAD START, first: `git cherry-pick -n aaa` - fix-up r124 of batch lane-78, ended superseded and folded into this one; its work on the same reds\nHEAD START, first: `git cherry-pick -n bbb` - fix-up r126 of batch lane-80, ended superseded and folded into this one; its work on the same reds"), "{said}");
}

/// THE REVIEW TIER (461 T173): past the builder's, a fix's and a measurement's steps are the first tier and the commit's Decisions
/// list - no plan section, `make decide` or plan review - and the hand-in waits on the checks, not a review.
#[test]
fn past_the_builder_s_review_tier_the_block_ends_at_the_decisions_list() {
    let (dir, root) = world("brief-tier");
    crate::tests::at_tier(&root, "develop-to-main");
    let e = env(&dir);
    let ask = |a: &[&str]| {
        let r = run(&words(a), &root, &e, "");
        assert_eq!(r.code, 0, "{}", r.stderr);
        let n = real_length(&r.stdout, &dir);
        assert!(n < 2000, "{n}");
        r.stdout
    };
    let listed = "a `Decisions:` list in MSG's body (the shape chosen first, then each choice the task line and plan left open, with its why). No plan section, `make decide`, plan review or claims step (review-tier develop-to-main).";
    let fix = ask(&["T01", "9001", "fix"]);
    assert!(fix.contains(&format!("STOP POINT (fix): the work as SHAPE says - red-first for a bug or behavior, the old code's failing counts reported - then {listed}\n")), "{fix}");
    let hand_in =
        fix.contains("HAND IN last, the checks clean, your one commit: `make builder-done");
    assert!(hand_in, "{fix}");
    assert!(!fix.contains("make plan-delta"), "{fix}");
    // 462 T599: the coordinator's sweep hint, given by SWEEP=1, follows the SHAPE line; it holds the block under the cap
    let swept = super::hinted(&words(&["T01", "9001", "fix"]), &root, &e, "", true);
    assert_eq!(swept.code, 0, "{}", swept.stderr);
    assert!(
        swept
            .stdout
            .contains(&format!("\n{SHAPE}{HINT}Make no advisor")),
        "{}",
        swept.stdout
    );
    let n = real_length(&swept.stdout, &dir);
    assert!(n < 2000, "{n}");
    assert!(!fix.contains(HINT), "{fix}");
    let measured = ask(&["T01", "9001", "measurement", "1", "2"]);
    let lever = measured.contains(&format!("file each lever you price; then {listed}\n"));
    assert!(lever, "{measured}");
    // 462 T599: a measurement changes no source, so it is given no SHAPE line, nor the hint
    assert!(!measured.contains("SHAPE:"), "{measured}");
    let hand_in = measured.contains("HAND IN last, the record written, your one commit");
    assert!(hand_in, "{measured}");
    // 464 T69 (3): the measurement's HAND IN line names the account its hand-in refuses without; no other kind's does
    let account =
        " MSG: each task on `Completes: T<n>` or `Leaves open: T<n> -> T<filed>`. A conflict";
    assert!(measured.contains(account), "{measured}");
    assert!(!fix.contains("Completes:"), "{fix}");
}

/// 464 T03: a `why` `main` repair (the taking of main could not finish its merge) is briefed as filed - `T=r<n> F=main`, its id
/// its task, no feature directory read, no task line, no departure asked - its tree handed out at `staging` with the land crate's
/// `--keep merge <main>` door run there, its block exporting no feature and naming no plan section; a revert that cannot be made
/// and a red merge each say where the tree stands; a `with` entry's line names its carry back.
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
        &root,
        ".git/l7r-lane/repairs.jsonl",
        &format!("{{\"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"main-{main}\", \"why\": \"main\", \"units\": [\"rust/lib.rs (both changed)\"], \"attempt\": \"{attempt}\"}}\n"),
    );
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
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
        &words(&["r1", "main", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = dir.join("repo-b1");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert_eq!(
        std::fs::read_to_string(&args).unwrap(),
        format!("land --keep merge {main}\n")
    );
    let line = format!("REPAIR r1 (batch main-{main}, integrate: main not taken): your tree stands at staging's tip, origin/main {} merged in uncommitted - resolve what stands unmerged, `git add` it, make it green; your hand-in is the merge. Read first: the merge {attempt}; in conflict: rust/lib.rs (both changed)\n", &main[..10]);
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    assert!(!r.stdout.contains("SPECIFY_FEATURE"), "{}", r.stdout);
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
    let f = crate::builder_done::found(&words(&["r1", "main"]), &root, "main r1: the merge", "")
        .ok()
        .unwrap();
    let kept = f.integrated(&"c".repeat(40), "refs/heads/staging");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let said = format!("builder-done: {} committed as cccccccccc (\"main r1: the merge\"), the integrate repair's commit: refs/heads/staging moved onto it - no done ref, no hand-in for the lane to batch\n", tree.display());
    assert!(kept.stdout.starts_with(&said), "{}", kept.stdout);
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let done = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    let answers = done.ends_with("\"repair_of\":\"r1\",\"base\":\"staged\"}");
    assert!(answers && !done.contains("handed_in"), "{done}");
    let refs = ["for-each-ref", "--format=%(refname)", "refs/l7r/done"];
    assert_eq!(git(&root, &refs), "");
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
}

/// 464 T03: the other staged entries' lines and handouts - a revert that cannot be made, a red merge of main, a `with` entry's
/// carry back.
#[test]
fn the_other_staged_repairs_are_lined_and_taken_as_filed() {
    let revert = Repair {
        id: "r3".to_owned(),
        kind: "integrate".to_owned(),
        batch: "9001-4".to_owned(),
        why: "revert".to_owned(),
        attempt: "git revert --no-commit of x on staging".to_owned(),
        units: vec!["rust/lib.rs".to_owned()],
        changes: vec!["c".repeat(40)],
        ..Repair::default()
    };
    assert_eq!(super::repair_line(&revert, std::path::Path::new("/nowhere")), format!("REPAIR r3 (batch 9001-4, integrate: revert cannot be made): your tree stands at staging's tip, {} reverted uncommitted, the record put back - resolve what stands unmerged, `git add` it, make it green. Read first: the revert git revert --no-commit of x on staging; in conflict: rust/lib.rs", "c".repeat(10)));
    assert_eq!(
        super::take(&ask_of("T01"), "9001", Some(&revert), true),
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
    assert!(super::repair_line(&red, std::path::Path::new("/nowhere")).starts_with("REPAIR r3 (batch 9001-4, integrate: red merge of main): your tree stands at staging's tip, which holds the merge - fix the red on top. Read first: the gate's output /l/main-1.log"));
    assert_eq!(
        super::take(&ask_of("r3"), "main", Some(&red), true),
        words(&["take", "r3", "main", "at=refs/heads/staging"])
    );
    let with = Repair {
        why: "with".to_owned(),
        ..revert
    };
    assert!(super::repair_line(&with, std::path::Path::new("/nowhere")).contains("(batch 9001-4, integrate: carried back, it stops): the lane ejected cccccccccc, applied in your tree uncommitted"));
    assert_eq!(
        super::take(&ask_of("T01"), "9001", Some(&with), true),
        words(&["take", "T01", "9001", "conflict-kept"])
    );
    // 464 T139: a red repair's ejected changes are picked onto staging at `staged`, and built on at the start elsewhere
    let fix = Repair {
        kind: "fix".to_owned(),
        why: "red".to_owned(),
        changes: vec!["c".repeat(40), "d".repeat(40)],
        ..with
    };
    assert_eq!(
        super::take(&ask_of("T01"), "9001", Some(&fix), true),
        words(&[
            "take",
            "T01",
            "9001",
            "at=refs/heads/staging",
            &format!("keep=pick:{},{}", "c".repeat(40), "d".repeat(40))
        ])
    );
    assert_eq!(
        super::take(&ask_of("T01"), "9001", Some(&fix), false),
        words(&["take", "T01", "9001"])
    );
}

/// 464 T86: a check run is waited on in 170 s blocks, since a subagent's foreground call is moved to the background at 180 s; and a
/// repair's fix block names the coverage repair's `make crate-checks` only where a red its REPAIR line names is coverage (the cap).
#[test]
fn the_checks_line_names_the_170_s_wait_and_a_repair_s_coverage_note_only_on_a_coverage_red() {
    let (dir, _root) = world("brief-wait");
    let at = |units: &[&str]| {
        let r = Repair {
            kind: "fix".to_owned(),
            units: units.iter().map(|&u| u.to_owned()).collect(),
            ..Repair::default()
        };
        super::block(
            &ask_of("T01"),
            ("9001", "9001-x"),
            &dir.join("repo-b1"),
            &dir.join("h.md"),
            (Some(&r), ""),
        )
    };
    let wait =
        " Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.\n";
    let note = " (a batch gate's coverage repair: `make crate-checks`).";
    let covered = at(&["rust/x/src/f1.rs cover-run"]);
    assert!(covered.contains(&format!("{note}{wait}")), "{covered}");
    let linted = at(&["rust/x lint"]);
    assert!(!linted.contains(note), "{linted}");
    assert!(linted.contains(&format!("the landing tier's.{wait}")),);
}

/// A fix's ask of 9001 for repair r3.
fn ask_of(t: &str) -> super::Ask<'_> {
    super::Ask {
        task: t,
        feature: "9001",
        kind: "fix",
        jobs: 1,
        measures: "",
        crates: "",
        blocks: "",
        load: false,
        entry: "",
        repair: "r3",
        sweep: false,
    }
}

mod departs;
mod develop;
mod owed;
mod taskless;

/// 462 T588: the brief's line of the pool's log records the builder-reuse it was briefed under, and at `warm` the session is told it
/// may send the block to a builder that has reported; the block itself is the same, so its length under the cap does not move.
#[test]
fn a_brief_records_its_builder_reuse_and_at_warm_tells_the_session() {
    let (dir, root) = world("brief-reuse");
    put(
        &root,
        l7r_shared::switches::FILE,
        &serde_json::json!({"builder-reuse": {"state": "warm"}, "review-tier": {"state": "builder"}}).to_string(),
    );
    let e = env(&dir);
    let r = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(r.stderr.contains("builder-brief: builder-reuse is warm (make tiers): this block may go whole by SendMessage to a builder that has reported and holds no tree"), "{}", r.stderr);
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(log.contains("\"kind\":\"fix\",\"reuse\":\"warm\"}"),);
}

/// 464 T124 (lane-34's f56): a review finding a stale task line alone answers is the fix-up's to restate, so its block says so.
#[test]
fn a_fix_up_may_restate_a_task_line_a_finding_names() {
    let restated =
        super::FIXUP_STOP.contains("may be restated to match the code, constitution XIV");
    assert!(restated);
}

/// 464 T153: lint leaves the builder (the GM for feature 462: "any amount of time that we spend fixing lint errors in the builders
/// affects our task throughput"; 2026-11-30: "every time we do linting in the builders it ends up being a bad idea"). A brief's
/// CHECKS line runs `make builder-checks` without lint - 464 T123's `BUILDER_LINT=1` reversed - but for a lint-repair brief, whose
/// REPAIR line names a lint red: there the lint is the job.
#[test]
fn only_a_lint_repair_s_checks_line_turns_lint_on() {
    let (dir, _root) = world("brief-lint");
    let at = |repair: Option<&[&str]>| {
        let r = repair.map(|units| Repair {
            kind: "fix".to_owned(),
            units: units.iter().map(|&u| u.to_owned()).collect(),
            ..Repair::default()
        });
        super::block(
            &ask_of("T01"),
            ("9001", "9001-x"),
            &dir.join("repo-b1"),
            &dir.join("h.md"),
            (r.as_ref(), ""),
        )
    };
    for plain in [
        at(None),
        at(Some(&["rust/x/src/f1.rs cover-run"])),
        at(Some(&["rust/x test"])),
    ] {
        assert!(!plain.contains("BUILDER_LINT"), "{plain}");
        let off = plain.contains("first tier only: `make builder-checks CRATE=");
        assert!(off, "{plain}");
    }
    let linted = at(Some(&["rust/x lint"]));
    let on = linted.contains("first tier only: `BUILDER_LINT=1 make builder-checks CRATE=");
    assert!(on, "{linted}");
}

/// 465 T03 (lane-48's f83): a red alone batch's entry, held under `main` with its id its task, stands at `staging`'s tip, which holds
/// develop's own commits, nothing kept, and is lined from its gate's output.
#[test]
fn a_red_alone_batch_s_repair_is_lined_and_taken_at_staging() {
    let red = Repair {
        id: "r5".to_owned(),
        key: "main".to_owned(),
        tasks: vec!["r5".to_owned()],
        kind: "integrate".to_owned(),
        batch: "lane-48".to_owned(),
        why: "red".to_owned(),
        attempt: "/l/lane-48-1.log".to_owned(),
        units: vec!["rust/gate/crates/lane test".to_owned()],
        ..Repair::default()
    };
    assert_eq!(super::repair_line(&red, std::path::Path::new("/nowhere")), "REPAIR r5 (batch lane-48, integrate: develop's own commits, red alone): your tree stands at staging's tip, which holds them - fix it on top, green; your hand-in is ONE commit there. Read first: the gate's output /l/lane-48-1.log");
    assert_eq!(
        super::take(&ask_of("r5"), "main", Some(&red), true),
        words(&["take", "r5", "main", "at=refs/heads/staging"])
    );
}
