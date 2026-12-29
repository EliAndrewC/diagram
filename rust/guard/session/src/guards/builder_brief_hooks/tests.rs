// The guard over a fixture pool. A builder's dispatch is held to its marker; a check, a reader of no pool tree and the claims round
// pass; the escape is taken only on a line of its own.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{decide, refusal, verdict, Said};
use karo_hooks::protocol::{Answer, Event};
use karo_lane_facts::builder_brief::Marker;
use karo_os::session::Session;
use karo_text::builder_pool::{write, Tree};

const T271: &str = "/m/.worktrees/b1";

// The pool under `.worktrees/`: `b1` held by one task, `b2` free, `b3` held by a task that named no feature, `b4` by a bundle.
fn pool() -> Vec<Tree> {
    let tree = |name: &str, feature: &str, tasks: &[&str]| Tree {
        tree: PathBuf::from(format!("/m/.worktrees/{name}")),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    vec![
        tree("b2", "", &[]),
        tree("b1", "451", &["T334"]),
        tree("b3", "", &["T9"]),
        tree("b4", "451", &["T299", "T282"]),
    ]
}

fn call(kind: &str, prompt: &str) -> Value {
    json!({"tool_name": "Agent", "tool_input": {"subagent_type": kind, "prompt": prompt}})
}

fn said(prompt: &str) -> Said {
    verdict(&call("", prompt), &pool())
}

fn marker(kind: &str, jobs: usize, task: &str, tree: &str) -> Marker {
    Marker {
        feature: "451".to_owned(),
        task: task.to_owned(),
        kind: kind.to_owned(),
        jobs,
        tree: PathBuf::from(tree),
    }
}

// A brief with the block's marker for `kind`, then `body`.
fn brief(kind: &str, body: &str) -> String {
    format!(
        "{}\nBlocks: none\nWork in {T271} only.\n{body}\n",
        marker(kind, 1, "T334", T271).line()
    )
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
// Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
#[test]
fn only_a_builder_s_dispatch_is_judged() {
    let named = format!("Build 451 T334 in the pool worktree {T271} (work only there).");
    // a builder: no type, general-purpose, claude or the builder's own defined agent, naming a pool tree
    for kind in ["", "general-purpose", "claude", "builder"] {
        let v = verdict(&call(kind, &named), &pool());
        let want = Said::NoMarker("T334".to_owned(), "451".to_owned());
        assert_eq!(v, want, "{kind}");
    }
    // a check, a reader that cannot edit, another tool, the claims round, a dispatch naming no pool tree
    for kind in ["spec-fidelity", "Explore", "impl-drift"] {
        assert_eq!(verdict(&call(kind, &named), &pool()), Said::Pass, "{kind}");
    }
    let mut bash = call("", &named);
    bash["tool_name"] = json!("Bash");
    assert_eq!(verdict(&bash, &pool()), Said::Pass);
    assert_eq!(verdict(&json!({"tool_name": "Agent"}), &pool()), Said::Pass);
    for prompt in [
        format!("  Run the claims round for feature 451 T334; the builder's tree is {T271}."),
        "Read /m/.worktrees/coordinator/docs/x.md and report.".to_owned(),
        // a longer name that only starts as a pool tree's, and the coordinator's own tree
        format!("Read {T271}0/x and {T271}-land/y and /m/.worktrees/coordinator/z."),
        // a sentence that mentions the marker
        "The block opens `BUILDER-BRIEF <feature> <task> KIND=<kind> JOBS=<n> TREE=<path>`."
            .to_owned(),
    ] {
        assert_eq!(said(&prompt), Said::Pass, "{prompt}");
    }
    // a tree named at a sentence's end, and one as a path's parent, are named
    for prompt in [format!("Work in {T271}."), format!("Read {T271}/Makefile")] {
        assert!(matches!(said(&prompt), Said::NoMarker(..)), "{prompt}");
    }
    // a neighbor's free tree named beside the held one: the held one's task is the command's; a free tree alone names none
    let both = "Another builder is in /m/.worktrees/b2. Work in /m/.worktrees/b3.";
    assert_eq!(said(both), Said::NoMarker("T9".to_owned(), String::new()));
    assert_eq!(
        said("Work in /m/.worktrees/b2"),
        Said::NoMarker(String::new(), String::new())
    );
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
// Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
#[test]
fn a_builder_s_brief_written_by_hand_into_the_coordinator_s_tree_is_held_to_the_marker() {
    // a brief with the block's STOP POINT line and no marker, naming the coordinator's tree or no tree at all
    let rule = |prompt: &str| refusal(&said(prompt)).map(|(_, rule)| rule);
    for prompt in [
        "Fix 451 T240 in /m/.worktrees/coordinator, the session's tree.\nSTOP POINT (fix): red-first, then the plan section.",
        "  STOP POINT: stop at the plan review.\nBuild 451 T237.",
    ] {
        assert_eq!(rule(prompt), Some("stop-point-no-marker"), "{prompt}");
        let claude = refusal(&verdict(&call("claude", prompt), &pool()));
        assert_eq!(claude.map(|(_, rule)| rule), Some("stop-point-no-marker"));
    }
    // a pool tree named falls under the no-marker rule; a marker borne out passes; a check, the claims round, a mention and the escape pass
    let pooled = format!("Work in {T271}.\nSTOP POINT (fix): red-first.");
    assert!(matches!(said(&pooled), Said::NoMarker(..)));
    assert_eq!(
        said(&brief("fix", "STOP POINT (fix): red-first.")),
        Said::Pass
    );
    let stop = "Fix it in /m/.worktrees/coordinator.\nSTOP POINT (fix): red-first.";
    assert_eq!(verdict(&call("impl-drift", stop), &pool()), Said::Pass);
    let round = format!("Run the claims round for feature 451.\n{stop}");
    assert_eq!(said(&round), Said::Pass);
    assert_eq!(
        said("Read /m/.worktrees/coordinator: a builder's STOP POINT is its plan review."),
        Said::Pass
    );
    let why = format!("{stop}\nBUILDER_BRIEF_OK: a repair staged in the coordinator");
    assert_eq!(
        said(&why),
        Said::Escaped("a repair staged in the coordinator".to_owned())
    );
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
#[test]
fn a_marker_is_held_to_its_kind_its_jobs_and_the_pool() {
    assert_eq!(said(&brief("build-half", "Build it.")), Said::Pass);
    assert_eq!(said(&brief("fix", "Job 2: fix the reader.")), Said::Pass);
    let with = |m: &Marker| said(&format!("{}\nthe task", m.line()));
    let odd = marker("mechanism", 1, "T334", T271);
    assert_eq!(with(&odd), Said::Kind(odd.clone()));
    let many = marker("fix", 4, "T334", T271);
    assert_eq!(with(&many), Said::Jobs(many.clone(), 3));
    assert_eq!(with(&marker("fix", 3, "T334", T271)), Said::Pass);
    // a tree no pool holds (no pool tree named either: the marker alone is judged), another task's, a free one, another feature's
    let gone = marker("fix", 1, "T334", "/m/.worktrees/b9");
    assert_eq!(
        with(&gone),
        Said::Tree(gone.clone(), "not a pool tree".to_owned())
    );
    let other = marker("fix", 1, "T335", T271);
    assert_eq!(
        with(&other),
        Said::Tree(other.clone(), "held by 451 T334".to_owned())
    );
    let free = marker("fix", 1, "T334", "/m/.worktrees/b2");
    assert_eq!(
        with(&free),
        Said::Tree(free.clone(), "held by free".to_owned())
    );
    let mut theirs = marker("fix", 1, "T334", T271);
    theirs.feature = "449".to_owned();
    assert_eq!(
        with(&theirs),
        Said::Tree(theirs.clone(), "held by 451 T334".to_owned())
    );
    // a bundle: the marker names every task joined by commas, in any order, or one of them; a task the hold lacks is not held
    let t272 = "/m/.worktrees/b4";
    for tasks in ["T299,T282", "T282,T299", "T282"] {
        assert_eq!(with(&marker("fix", 2, tasks, t272)), Said::Pass, "{tasks}");
    }
    let wider = marker("fix", 1, "T299,T300", t272);
    let holder = "held by 451 T299,T282".to_owned();
    assert_eq!(with(&wider), Said::Tree(wider.clone(), holder));
    let prose = format!("Build 451 T299 and T282 as one bundle in {t272}.");
    let want = Said::NoMarker("T299,T282".to_owned(), "451".to_owned());
    assert_eq!(said(&prose), want);
    // a hold that named no feature is held for any
    assert_eq!(
        with(&marker("fix", 1, "T9", "/m/.worktrees/b3")),
        Said::Pass
    );
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.measurement_edits_nothing.
#[test]
fn a_measurement_brief_that_orders_an_edit_is_refused_narrowly() {
    for (body, line) in [
        ("Job 1, the measurement.\nJob 2, only if job 1 shows a safe rule: build it in slot.rs's callers", "Job 2, only if job 1 shows a safe rule: build it in slot.rs's callers"),
        ("  job 2: then FIX what it shows, red-first", "job 2: then FIX what it shows, red-first"),
        ("Part 3 - implement the lever", "Part 3 - implement the lever"),
        ("Step 2: patch the reader", "Step 2: patch the reader"),
        ("Job 3: the tests, red-first", "Job 3: the tests, red-first"),
    ] {
        let m = marker("measurement", 1, "T334", T271);
        assert_eq!(said(&brief("measurement", body)), Said::Edits(m, line.to_owned()), "{body}");
    }
    // what it does not catch, and a measurement that orders none
    for body in [
        "Measure it, then fix what you find.",
        "(2) fix the reader",
        "Job 2: change the reader",
        "Job 1: time the prefix of each build",
        "Measure the seven crates; change no source.",
    ] {
        assert_eq!(said(&brief("measurement", body)), Said::Pass, "{body}");
    }
    // the line shown is cut at 120 characters
    let long = format!("Job 2: fix {}", "x".repeat(200));
    let shown: String = long.chars().take(120).collect();
    let m = marker("measurement", 1, "T334", T271);
    assert_eq!(said(&brief("measurement", &long)), Said::Edits(m, shown));
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
#[test]
fn the_escape_is_a_line_of_its_own_with_a_reason() {
    let named = format!("Read the log under {T271} and report.");
    for (line, want) in [
        (
            "BUILDER_BRIEF_OK: a reader of one log",
            Said::Escaped("a reader of one log".to_owned()),
        ),
        (
            "  BUILDER_BRIEF_OK=\"a reader of one log\"",
            Said::Escaped("a reader of one log".to_owned()),
        ),
        ("BUILDER_BRIEF_OK:", Said::NoReason),
        ("BUILDER_BRIEF_OK: short", Said::NoReason),
        (
            "BUILDER_BRIEF_OK: <reason: 2+ words, 8+ characters>",
            Said::NoReason,
        ),
    ] {
        assert_eq!(said(&format!("{named}\n{line}\n")), want, "{line}");
    }
    // quoted in a sentence, as a brief about this guard may do: not taken
    let quoted = format!(
        "{named} The escape is `BUILDER_BRIEF_OK=\"<reason: 2+ words, 8+ characters>\"` in the prompt."
    );
    assert!(matches!(said(&quoted), Said::NoMarker(..)));
    // checked before the marker's refusals, and never for a dispatch that is no builder's
    let odd = format!(
        "{}\nBUILDER_BRIEF_OK: a fixture for a suite",
        marker("odd", 9, "T1", "/x").line()
    );
    assert_eq!(
        said(&odd),
        Said::Escaped("a fixture for a suite".to_owned())
    );
    assert_eq!(said("BUILDER_BRIEF_OK: a reader of one log"), Said::Pass);
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
// Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
// Asserts BUILDER_BRIEF_FROM_TOOLING.measurement_edits_nothing.
#[test]
fn each_refusal_prints_the_command_that_makes_the_brief() {
    assert_eq!(refusal(&Said::Pass), None);
    assert_eq!(refusal(&Said::Escaped("a b c d e".to_owned())), None);
    let m = marker("measurement", 5, "T334", T271);
    let all = "KIND=fix|measurement|build-half|closing-half";
    for (said, rule, words) in [
        (Said::NoReason, "BUILDER_BRIEF_OK-no-reason", "BUILDER_BRIEF_OK with no reason".to_owned()),
        (Said::NoMarker("T334".to_owned(), "451".to_owned()), "no-marker", format!("make builder-brief T=T334 F=451 {all} [JOBS=<n>]")),
        (Said::NoMarker(String::new(), String::new()), "no-marker", format!("make builder-brief T=<task> F=<feature> {all}")),
        (Said::Kind(m.clone()), "unknown-kind", format!("KIND=measurement is no builder's kind.\n\nRun: make builder-brief T=T334 F=451 {all}")),
        (Said::Jobs(m.clone(), 3), "too-many-jobs", "JOBS=5 - a brief holds at most 3 jobs".to_owned()),
        (Said::Jobs(m.clone(), 3), "too-many-jobs", "make builder-brief T=T334 F=451 KIND=measurement JOBS=<1-3>".to_owned()),
        (Said::Tree(m.clone(), "held by 451 T9".to_owned()), "tree-not-held", format!("{T271} is not held by 451 T334 in the pool (held by 451 T9).\n\nRun: make builder-brief T=T334 F=451 KIND=measurement")),
        (Said::Edits(m.clone(), "Job 2: fix it".to_owned()), "measurement-edits", "`Job 2: fix it`".to_owned()),
        (Said::Edits(m.clone(), String::new()), "measurement-edits", "then: make builder-brief T=T334 F=451 KIND=fix".to_owned()),
    ] {
        let (text, named) = refusal(&said).unwrap();
        assert_eq!(named, rule);
        assert!(text.starts_with("BLOCKED (builder-brief): ") && text.contains(&words), "{text}");
        assert_eq!(text.contains("BUILDER_BRIEF_OK: <reason: 2+ words, 8+ characters>"), rule != "BUILDER_BRIEF_OK-no-reason");
    }
}

// A main checkout `m/` with two worktrees under `.worktrees/`, `coordinator` and `b1`, laid out as files alone so that no git is
// started. The checkout's `.git` holds the one registry: the coordinator's entry first, then `b1` held by a task. Each worktree's `.git`
// is a file naming `.git/worktrees/<id>`, whose `commondir` is `../..`. Returns the checkout, the coordinator's tree and `b1`.
pub(super) fn layout_world(dir: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let main = dir.join("m");
    let common = main.join(".git");
    let coordinator = main.join(".worktrees/coordinator");
    let tree = main.join(".worktrees/b1");
    for (at, id) in [(&coordinator, "coordinator"), (&tree, "b1")] {
        let gd = common.join("worktrees").join(id);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(at).unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(at.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
    }
    let entry = |at: &PathBuf, holder: &str, tasks: &[&str]| Tree {
        tree: at.clone(),
        feature: holder.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    let coordinating = entry(&coordinator, "", &[karo_text::builder_pool::COORDINATOR]);
    write(&common, &[coordinating, entry(&tree, "451", &["T334"])]).unwrap();
    (main, coordinator, tree)
}

// The whole guard where pool trees stand under `<checkout>/.worktrees/` and the registry is the checkout's own
// `.git/builder-pool.json`. A dispatch naming such a tree with no marker is held, which catches a prefilter that looks only for clones
// under `.clones/`. The escape passes, a marker the registry bears out passes, and one for a tree it does not hold is refused.
// Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
// Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
#[test]
fn the_new_layout_s_pool_trees_are_read_and_held() {
    karo_os::log::quiet();
    let dir = karo_os::tempdir::TempDir::new("builder-brief-layout");
    let (main, coordinator, tree) = layout_world(&dir);
    let run = |prompt: &str| {
        let input = call("builder", prompt);
        let mut s = Session::from_input(&input);
        s.main_seam = Some(main.to_string_lossy().into_owned());
        decide(
            &Event {
                name: "PreToolUse".to_owned(),
                input,
            },
            &s,
        )
    };
    let named = format!("Build T334 in {}.", tree.display());
    assert!(
        matches!(&run(&named)[..], [Answer::Refuse(t)] if t.contains("make builder-brief T=T334 F=451 KIND="))
    );
    assert!(run(&format!("{named}\nBUILDER_BRIEF_OK: a fixture for a test")).is_empty());
    let good = Marker {
        feature: "451".to_owned(),
        task: "T334".to_owned(),
        kind: "fix".to_owned(),
        jobs: 1,
        tree: tree.clone(),
    };
    assert!(run(&format!("{}\n{named}", good.line())).is_empty());
    // a marker for a tree no registry holds, with no pool tree's path in the prompt: still read
    let stray = marker("fix", 1, "T334", "/elsewhere/x");
    assert!(
        matches!(&run(&stray.line())[..], [Answer::Refuse(t)] if t.contains("not a pool tree"))
    );
    // a dispatch naming neither is answered before any registry is read
    assert!(run("Summarize docs/guidance/maps/usage.md").is_empty() && run("").is_empty());
    // the coordinator's own tree is no builder's: a dispatch naming it is no pool tree's
    assert!(run(&format!(
        "Read {}/docs/guidance/maps/usage.md and report.",
        coordinator.display()
    ))
    .is_empty());
}

mod agent;
mod coverage;
mod resume;

// A builder told to build on another task's commit moves its tree's HEAD onto work that is not its own, so such a line is refused for
// every kind.
// Asserts BUILDER_BRIEF_FROM_TOOLING.no_build_on.
#[test]
fn a_brief_line_that_asks_to_build_on_another_task_s_commit_is_refused() {
    for kind in ["fix", "measurement", "build-half", "closing-half"] {
        for line in [
            "T240 is handed in, not landed: build on their commits.",
            "Build on 468 T240's commit 26b0d2c702 first.",
            "building on top of T240, then add the refusal",
            "First git checkout 26b0d2c702 in the tree.",
            "Reset your HEAD to staging's tip before you start.",
            "Move the tree's HEAD to T240's done commit.",
        ] {
            let (got, want) = (
                said(&brief(kind, line)),
                Said::BuildOn(marker(kind, 1, "T334", T271), line.to_owned()),
            );
            assert_eq!(got, want, "{line}");
        }
    }
    // the tooling's own lines, and a line of work that names no commit to stand on
    for body in [
        "builder-tree: it builds on task/468-T240 (26b0d2c702, \"x\"), not yet carried: applied onto the tree's start uncommitted",
        "builder-brief: dispatch it as subagent_type \"builder\"",
        "HAND IN last, the checks clean, your one commit.",
        "The hand-in builds the commit itself; check out the plan section first.",
        "Build the refusal on the guard's verdict.",
    ] {
        assert_eq!(said(&brief("fix", body)), Said::Pass, "{body}");
    }
    build_on_misreads();
    let m = marker("fix", 1, "T334", T271);
    let (text, rule) = refusal(&Said::BuildOn(m, "build on their commits".to_owned())).unwrap();
    assert_eq!(rule, "build-on-commit");
    for words in [
        "commit:\n  build on their commits\nA builder",
        "make builder-done carries staging's tip forward itself",
        "first: make builder-brief T=T334 F=451 KIND=fix BLOCKS=\"<feature> T<n>\"",
    ] {
        assert!(text.contains(words), "{text}");
    }
}

// Lines on both sides of the rule, most of them from real briefs. The first group only names another task or commit - a list of tags
// "to build on", a task that "builds on" this one, the plan's "head" moved, a tree another task is "building on" - and passes. The second
// asks for it, or for a check-out, merge or cherry-pick of a named commit or task branch, and is refused.
fn build_on_misreads() {
    let mut wrong = [
        "Notes: the GM's words are in specs/open/features/477-lane-builder-followups/request.md (2026-12-10, \"we should judge the ratio of tasks \
         closed to tasks opened not as a single number only ... but by category\"). Existing tags to build on: [bugfix] (301 \
         tasks), [perf] (210), [blocking], [docs], [measurement], [tidy]; follow-ups already name their parent (\"Leaves open: X -> \
         Y\", \"carried from finding f<n> on <commit>, <task>\", \"filed by T<n>'s builder\"). The trial's figures command is make \
         pre-review-figures (477 T296).",
        "Notes: the revert stopped because 477 T363 (handed in since as 1b14839434, repair r449) builds on T11's process_idents code \
         (owed.rs, tests/speed.rs, rules.rs).",
        "Let plan-split move the head's decisions of finished tasks (or the head's oldest whole blocks) into a plan/ part named in \
         the plan's index, readable by make plan-section and the plan review as the open plan's parts are (477 T238, T331).",
        "its named rules the four wake layers: the lane's wake (make lane-wait), the unwoken Stop (477 T385's rule - move it from \
         POOL_TREES_KEPT_BUSY, re-cite its code exit), the conditional waiter (477 T397, building on b5) and the watchdog (477 \
         T398, building on b4) - write those two as rules whose code is still building",
        "The hand-in merges the task branch itself; check out the plan section first.",
    ]
    .into_iter()
    .filter(|line| said(&brief("fix", line)) != Said::Pass)
    .collect::<Vec<_>>();
    wrong.extend([
        "From the coordinator: 468 T267 (cceae2bd0b, handed in) made it idempotent. Check that first and build on T267's change.",
        "It builds on 477 T04's change to state_parts (d26a809dec, handed in, on staging).",
        "From the coordinator: this builds on 477 T18 (handed in as ee62db4840, on staging).",
        "From the coordinator: 477 T37 (ce908a92d2, on staging) is the base this builds on.",
        "- T10 (6b5c607486, process to docs/process/) is handed in, and your tree should build on it; check that it does.",
        "Bring it into view with `git show 926083465d` and build on it (merge staging's T184 change in if it is not in your tree).",
        "Cherry-pick 1b14839434 before you start.",
        "Then git merge task/477-T363 into the tree.",
        "Check out task/477-T363 and go on from there.",
    ]
    .into_iter()
    .filter(|line| {
        let want = Said::BuildOn(marker("fix", 1, "T334", T271), line.chars().take(120).collect());
        said(&brief("fix", line)) != want
    }));
    assert_eq!(wrong, Vec::<&str>::new(), "{} misread", wrong.len());
}

// A line that reports a checkout, reset, merge or cherry-pick of a named commit, or forbids one, asks for none and passes. The same
// commands are refused where the line orders them: at the head of a clause, after an instruction such as `Run`, or said of the builder.
// Asserts BUILDER_BRIEF_FROM_TOOLING.no_build_on.
#[test]
fn a_line_that_reports_a_git_command_passes_and_one_that_orders_it_does_not() {
    let mut wrong = [
        "T63's builder ran git merge 1b14839434 and lost its edits.",
        "From the coordinator: the lane's `git cherry-pick 1b14839434` stopped in conflict on 2026-12-20.",
        "The red began after a git checkout of task/477-T363 in b4.",
        "Read first: git merge 1b14839434 stopped in conflict, the log beside it.",
        "The log: git merge 1b14839434 into staging was aborted.",
        "What failed: git merge of 1b14839434 into staging.",
        "T63 ran git fetch and git reset --hard 1b14839434 by hand.",
        "T240 was reviewed and merged 1b14839434 into staging.",
        "Never git merge 1b14839434 here; the hand-in does.",
        "The hand-in of T240 failed because its builder had reset HEAD to 26b0d2c702.",
    ]
    .into_iter()
    .filter(|line| said(&brief("fix", line)) != Said::Pass)
    .collect::<Vec<_>>();
    wrong.extend(
        [
            "Run `git merge 1b14839434` before you start.",
            "- git cherry-pick 1b14839434",
            "2) git checkout task/477-T363",
            "Before you start, git reset --hard 1b14839434 in the tree.",
            "Do a git merge of 1b14839434.",
            "Bring the change in with `git merge 1b14839434`.",
            "You should git merge 1b14839434, which was handed in at noon.",
            "git -C /karo/.worktrees/b9 merge 1b14839434",
            "git merge 1b14839434 which was handed in at noon.",
            "T63 ran the gate, so git merge 1b14839434.",
            "You must reset your HEAD to 26b0d2c702.",
        ]
        .into_iter()
        .filter(|line| {
            let want = Said::BuildOn(marker("fix", 1, "T334", T271), (*line).to_owned());
            said(&brief("fix", line)) != want
        }),
    );
    assert_eq!(wrong, Vec::<&str>::new(), "{} misread", wrong.len());
}

// An integrate repair's own line, which `make builder-brief` writes (`builder_brief/repair_lines.rs` of the crate `task_brief`), asks for
// no move of the tree's HEAD, though it names commits. Five of its forms pass here, in a fix's block and a fix-up's.
// Asserts BUILDER_BRIEF_FROM_TOOLING.no_build_on.
#[test]
fn an_integrate_repair_s_own_line_passes() {
    let main = "4f2a9c81d03b7e65a0c1f2d3e4b5a6978c0d1e2f";
    let attempt = "9e8d7c6b5a4f3e2d1c0b";
    for line in [
        format!("REPAIR r560 (batch main-{main}, integrate: main not taken): your tree stands at staging's tip, origin/main {} merged in uncommitted - resolve what stands unmerged, `git add` it, make it green; your hand-in is the merge. Read first: the merge git merge of origin/main {} into staging e65ac07656, aborted; in conflict: rust/Cargo.toml (a file the carry has no rule for) rust/guard/Cargo.toml (a file the carry has no rule for)", &main[..10], &main[..10]),
        format!("REPAIR r560 (batch main-{main}, integrate: red merge of main): your tree stands at staging's tip, which holds the merge - fix the red on top. Read first: the merge {attempt}"),
        format!("REPAIR r560 (batch check-1201, integrate: revert cannot be made): your tree stands at staging's tip, {} reverted uncommitted, the record put back - resolve what stands unmerged, `git add` it, make it green. Read first: {attempt}", &main[..10]),
        format!("REPAIR r560 (batch check-1201, integrate: an ended batch's fix-up not carried): your tree stands at staging's tip, the fix-up {} applied uncommitted - resolve what stands unmerged, `git add` it, make it green; your hand-in is the carry. Read first: {attempt}", &main[..10]),
        format!("REPAIR r560 (batch main-{main}, integrate: carry in conflict): the lane ejected {}, applied in your tree uncommitted - resolve what stands unmerged, `git add` it, make it green. Read first: {attempt}", &main[..10]),
    ] {
        for kind in ["fix", "fixup"] {
            assert_eq!(said(&brief(kind, &line)), Said::Pass, "{line}");
        }
    }
    // a line not opening as the tooling's own is still judged
    let line = "Notes (integrate: main not taken): git merge 1b14839434 into the tree first.";
    let want = Said::BuildOn(marker("fix", 1, "T334", T271), line.to_owned());
    assert_eq!(said(&brief("fix", line)), want);
}

// A marker the pool bears out is still refused where the lane's runner launched a builder into its tree that still lives, by its launch
// record, its pid and the marker in its environment. The refusal names that builder, and once it is gone the marker passes. The builder
// here is this test's own child, its process group killed by the test.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_marker_whose_tree_the_runner_s_live_builder_works_is_refused_naming_it() {
    use std::os::unix::process::CommandExt as _;
    let dir = karo_os::tempdir::TempDir::new("builder-brief-runner");
    let common = dir.path().join(".git");
    let tree = dir.path().join(".worktrees/b1");
    std::fs::create_dir_all(&tree).unwrap();
    let mark = "run-451-T334";
    let mut child = std::process::Command::new("sleep")
        .arg("300")
        .env(karo_lane_facts::agent::ENV, mark)
        .stdin(std::process::Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();
    let record = karo_lane_facts::launched::path(&common);
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(&record, format!("{{\"utc\": \"2026-12-16T08:44:47Z\", \"tree\": \"{}\", \"pid\": {pid}, \"marker\": \"{mark}\", \"agent_log\": \"/l/run.log\"}}\n", tree.display())).unwrap();
    let pool = vec![Tree {
        tree: tree.clone(),
        feature: "451".to_owned(),
        tasks: vec!["T334".to_owned()],
        since: String::new(),
    }];
    let m = Marker {
        feature: "451".to_owned(),
        task: "T334".to_owned(),
        kind: "fix".to_owned(),
        jobs: 1,
        tree: tree.clone(),
    };
    let prompt = format!("{}\nWork in {} only.\n", m.line(), tree.display());
    // until the child has started its program, `/proc` may not show the marker in its environment: wait up to 5 s
    let ms = std::time::Duration::from_millis;
    let _ = karo_base::poll::until(ms(5_000), ms(5), || {
        karo_lane_facts::agent::lives(Path::new("/proc"), u64::from(pid), mark)
    });
    let got = verdict(&call("builder", &prompt), &pool);
    let ran = |l: &karo_lane_facts::launched::Launch| {
        (l.pid, l.marker.as_str()) == (u64::from(pid), mark)
    };
    assert!(matches!(&got, Said::Runner(_, l) if ran(l)), "{got:?}");
    let (text, rule) = refusal(&got).unwrap();
    assert_eq!(rule, "runner-works-tree");
    assert!(text.starts_with(&format!("BLOCKED (builder-brief): builder {mark} (pid {pid}, launched 2026-12-16T08:44:47Z) works in {}: a second builder there\nwrites over its edits.\n\nWait: its report, or its end with none, wakes the session. Its output: /l/run.log\n", tree.display())), "{text}");
    // the group is the test's own child's, so the signal reaches nothing else
    karo_os::signal::send(
        karo_os::signal::Target::Group(pid),
        karo_os::signal::SIGKILL,
    );
    let _ = child.wait();
    assert_eq!(verdict(&call("builder", &prompt), &pool), Said::Pass);
}
