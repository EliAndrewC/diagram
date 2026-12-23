// CASE 1, THE HAND-IN WITH ITS TICK (486 T01; spec US3 scenario 1, SC-001): a builder's hand-in puts ONE commit on `staging`
// holding its work, its box ticked and the tick's archive move. Red on e935ac6d06's code: the hand-in commits the work alone, and
// the box waits for the promotion's tick on `develop` (477 T198) - the tick written apart from the work it records. Green since
// 486 T05 (`land`'s `hand_in/own_tick.rs`), with the refusal its tick may give (SC-005) and the ticks after it that meet the box
// already ticked (plan D11).

use l7r_gate_core::ci::fixtures::{git, put};
use std::fmt::Write as _;

use super::{handed, World, DEVELOP, SPEC, STAGING, WORK};

#[test]
fn a_hand_in_puts_its_work_its_ticked_box_and_its_archive_move_on_staging_in_one_commit() {
    let w = World::new("flow-hand-in");
    let was = w.tip(STAGING);
    assert!(!w.ticked_at(&was, "T01"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    // one commit on `staging`: its parent the tip the hand-in found
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    // the box ticked and moved to the archive in that same commit, T02 left open
    let tasks = w.tasks_at(&tip);
    assert!(w.ticked_at(&tip, "T01"), "{changed:?}\n{tasks}");
    assert!(!w.ticked_at(&tip, "T02"));
}

// SC-005 (FR-002): a hand-in whose task has no CLEAR plan review - review-tier `builder`, its section filled and never reviewed -
// is refused by its tick: nothing committed, `staging` where it stood, the work back in the tree uncommitted and its box open.
#[test]
fn a_hand_in_whose_task_has_no_clear_plan_review_is_refused_and_staging_is_unchanged() {
    let w = World::new("flow-hand-in-refused");
    let by = l7r_lane::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-14T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::REVIEW_TIER, "builder", by).unwrap();
    let section = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n\n### T01 (the flow's first task)\n\n- **Approach**: the flow's work, written and never reviewed.\n";
    put(&w.tree, &format!("{SPEC}/plan.md"), section);
    let was = w.tip(STAGING);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr
            .contains("hand-in: refused by the tick - nothing committed"),
        "{}",
        said.stderr
    );
    assert_eq!(w.tip(STAGING), was);
    // the work and the section still in the tree, uncommitted; the box open there
    let status = git(&w.tree, &["status", "--porcelain"]);
    assert!(status.contains("notes/"), "{status}");
    let open = std::fs::read_to_string(w.tree.join(format!("{SPEC}/tasks.md"))).unwrap();
    assert!(open.contains("- [ ] T01 "), "{open}");
}

// Plan D11: from the hand-in carrying its tick until 486 T06 and T07 land, the promotion's tick and the landing's meet the box
// already ticked - each passes it over, never refused, no `owed` tick line written, and main lands it ticked once.
#[test]
fn the_promotion_and_the_landing_pass_over_a_box_the_hand_in_ticked() {
    let w = World::new("flow-hand-in-ticked");
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    assert!(w.promote());
    let develop = w.tip(DEVELOP);
    assert!(w.ticked_at(&develop, "T01"), "{}", w.tasks_at(&develop));
    let lane = std::fs::read_to_string(w.common.join("l7r-lane/lane.jsonl")).unwrap_or_default();
    assert!(!lane.contains("promotion-tick"), "{lane}");
    assert!(!lane.contains("tick_why"), "{lane}");
    // no tick commit of the promotion's: develop's tree changes no task line of the hand-in's
    let moved = git(
        &w.root,
        &["diff", "--name-only", &hand_in, &develop, "--", SPEC],
    );
    assert_eq!(moved, "");
    let landed = w.land();
    assert_eq!(landed.code, 0, "{}\n{}", landed.stdout, landed.stderr);
    let main = w.tip("refs/remotes/origin/main");
    assert!(w.ticked_at(&main, "T01"), "{}", w.tasks_at(&main));
    assert_eq!(w.taken_at(&main), Vec::<String>::new());
}

// 485 T115: a hand-in refused after it regenerated a touched ident's `refs.json` (here by its tick, the plan review not CLEAR) is
// resumed and commits - the `refs.json` it wrote back to the base's own text held, never the work's change lost. Red before T115:
// the resume ended NOT VERIFIED on it (485 T65's hand-in, 2026-12-15).
#[test]
fn a_hand_in_refused_after_regenerating_a_refs_json_resumes_and_commits() {
    let w = World::new("flow-hand-in-refs");
    let refs = "docs/process/FLOW_RULE/refs.json";
    put(&w.root, "docs/process/FLOW_RULE/CLAUDE.md", "the summary\n");
    put(&w.root, "docs/process/FLOW_RULE/why.md", "Why.\n");
    put(&w.root, "docs/named.md", "under FLOW_RULE\n");
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ident"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let base = std::fs::read_to_string(w.root.join(refs)).unwrap();
    // the work touches the naming file and carries the refs.json out of date
    put(&w.tree, "docs/named.md", "under FLOW_RULE, again\n");
    put(&w.tree, refs, &base.replace("named.md", "stale.md"));
    let by = || l7r_lane::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-15T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::REVIEW_TIER, "builder", by()).unwrap();
    let section = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n\n### T01 (the flow's first task)\n\n- **Approach**: the flow's work.\n";
    put(&w.tree, &format!("{SPEC}/plan.md"), section);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert_eq!(std::fs::read_to_string(w.tree.join(refs)).unwrap(), base);
    // answered: the tier set back, the tick asks no plan review
    l7r_lane::tiers::set(
        &clone,
        l7r_lane::tiers::REVIEW_TIER,
        "develop-to-main",
        by(),
    )
    .unwrap();
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let changed = w.changed(&tip);
    assert!(changed.contains(&"docs/named.md".to_owned()), "{changed:?}");
    assert_eq!(
        git(&w.root, &["show", &format!("{tip}:{refs}")]),
        base.trim_end()
    );
}

// 495 T50: a hand-in that writes an ident's first `refs.json` hands in the list of each ident that file names whole - here
// FLOW_RULE, whose own history names NEW_RULE. 495 T46's hand-in (0fba7a942a) left the new file's line out of two such lists.
#[test]
fn a_hand_in_writing_a_first_refs_json_hands_in_the_lists_it_names_whole() {
    let w = World::new("flow-hand-in-first-refs");
    let own = "docs/process/FLOW_RULE";
    put(&w.root, &format!("{own}/CLAUDE.md"), "the summary\n");
    put(&w.root, &format!("{own}/why.md"), "Why.\n");
    put(&w.root, &format!("{own}/history.md"), "## Of NEW_RULE\n");
    put(&w.root, "docs/process/NEW_RULE/CLAUDE.md", "the new\n");
    put(&w.root, "docs/process/NEW_RULE/why.md", "Why.\n");
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the idents"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.tree, "docs/named.md", "under NEW_RULE\n");
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let refs = git(&w.root, &["show", &format!("{tip}:{own}/refs.json")]);
    let line = "\"docs/process/NEW_RULE/refs.json\"";
    assert!(refs.contains(line), "{refs}");
}

// 485 T176: a hand-in whose work removes a `tasks/` part `staging` holds (485's three stale parts) puts the removal on `staging`.
// Red on the old code: the carry's bare-box restoring read the removed part from the tree and the hand-in stopped on "No such
// file or directory", its work put back uncommitted.
#[test]
fn a_hand_in_that_removes_a_tasks_part_puts_the_removal_on_staging() {
    let w = World::new("flow-hand-in-part-removed");
    let part = format!("{SPEC}/tasks/02-t09.md");
    let filing = w.root.parent().unwrap().join("stale");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    put(&filing, &part, "- [ ] T09 a stale copy\n");
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "a stale part"]);
    let to = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &to]);
    git(&w.tree, &["checkout", "-q", "--detach", &to]);
    git(&w.tree, &["rm", "-q", &part]);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let changed = w.changed(&tip);
    assert!(changed.contains(&part), "{changed:?}");
    let listed = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", &tip, "--", &part],
    );
    assert_eq!(listed, "");
}

// 498 T07: a task that is a file of its own is handed in as a line's is: its file moved to `tasks/closed/` in the one commit, the lists as
// they stood, the box read as ticked there and once promoted.
#[test]
fn a_hand_in_of_a_task_that_is_a_file_moves_it_to_closed_in_its_one_commit() {
    let w = World::new("flow-hand-in-file");
    let filing = w.root.parent().unwrap().join("filing");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let lists = format!("{SPEC}/tasks.md");
    let text = std::fs::read_to_string(filing.join(&lists)).unwrap();
    let left: String = text
        .split_inclusive('\n')
        .filter(|l| !l.starts_with("- [ ] T01 "))
        .collect();
    assert_ne!(left, text);
    put(&filing, &lists, &left);
    let (open, closed) = (
        format!("{SPEC}/tasks/F900.T01.md"),
        format!("{SPEC}/tasks/closed/F900.T01.md"),
    );
    let own = "---\nid: F900.T01\ntitle: the flow's first task\n---\n\nWhy.\n";
    put(&filing, &open, own);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "900: T01 a file"]);
    let was = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &was]);
    git(&w.tree, &["checkout", "-q", "--detach", &was]);
    assert!(!w.ticked_at(&was, "T01"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    for path in [WORK, &open, &closed] {
        assert!(changed.iter().any(|c| c == path), "{path}: {changed:?}");
    }
    assert!(!changed.contains(&lists), "{changed:?}");
    assert!(w.ticked_at(&tip, "T01") && !w.ticked_at(&tip, "T02"));
    assert!(w.promote());
    assert!(w.ticked_at(&w.tip(DEVELOP), "T01"));
}

// 489 T85: a hand-in whose work first names an ident's rule in a test file - its older tests stating no rule, its `refs.json` as
// the base held it - is refused, nothing committed; its tests stated, it goes on to `staging`. Red on the old code: 489 T60's
// hand-in (96aa999967, 2026-12-18) regenerated the `refs.json` after the builder's checks had read it and judged nothing again,
// so 13 unstated tests stopped every validation batch from lane-588.
#[test]
fn a_hand_in_that_first_names_an_ident_in_an_unstated_test_file_is_refused() {
    let w = World::new("flow-hand-in-idents");
    let own = "docs/process/FLOW_RULE";
    let card = "the summary\n\n- `bites`: it bites.\n";
    put(&w.root, &format!("{own}/CLAUDE.md"), card);
    put(&w.root, &format!("{own}/why.md"), "Why.\n");
    put(&w.root, &format!("{own}/ident.json"), "{}\n");
    let tests = "rust/a/src/q/tests.rs";
    let older = "#[test]\nfn an_older_case() {}\n";
    put(&w.root, tests, older);
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ident"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let was = w.tip(STAGING);
    let new = "\n// Asserts FLOW_RULE.bites.\n#[test]\nfn a_new_case() {}\n";
    put(&w.tree, tests, &format!("{older}{new}"));
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr.contains(&format!(
            "{tests}: 1 test of the code citing FLOW_RULE names no rule of its card: an_older_case"
        )),
        "{}",
        said.stderr
    );
    assert_eq!(w.tip(STAGING), was);
    // answered: the older test states its rule
    let stated = format!("// Asserts FLOW_RULE.bites.\n{older}{new}");
    put(&w.tree, tests, &stated);
    handed(&w.hand_in());
    let changed = w.changed(&w.tip(STAGING));
    assert!(changed.contains(&tests.to_owned()), "{changed:?}");
}

// 490 T69: a repair spanning features (`T=T01,901:T03 F=900`, as r628's was) hands in: both features' boxes ticked on `staging` in
// its one commit. Red on the old code: the scratch ref was asked as `refs/l7r/hand-in/900-901:T03`, no valid ref name, and the
// hand-in stopped with its work put back.
#[test]
fn a_hand_in_spanning_two_features_lands_on_staging_with_both_boxes_ticked() {
    let w = World::new("flow-hand-in-spanning");
    let other = "specs/901-flow";
    put(&w.root, &format!("{other}/tasks.md"), "# Tasks - feature 901\n\n## Tasks\n\n- [ ] T03 [kind: mechanism/tooling] the other feature's task\n      research: rendering\n- [ ] T04 [kind: mechanism/tooling] left open\n      research: rendering\n");
    put(
        &w.root,
        &format!("{other}/plan.md"),
        "# Plan - feature 901\n",
    );
    put(&w.root, &format!("{other}/spec.md"), super::SPEC_MD);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "901 opened"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let mut trees = l7r_base::builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.tasks = vec!["T01".to_owned(), "901:T03".to_owned()];
    }
    l7r_base::builder_pool::write(&w.common, &trees).unwrap();
    let was = w.tip(STAGING);
    put(&w.tree, WORK, "the flow's work\n");
    let args = ["T01,901:T03".to_owned(), super::FEATURE.to_owned()];
    let var = |name: &str| match name {
        "MSG" => "900 T01, 901 T03: the repair\n\nDecisions: none".to_owned(),
        _ => String::new(),
    };
    handed(&l7r_gate_land::hand_in_with(&args, &w.tree, &var));
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    assert!(w.ticked_at(&tip, "T01"), "{}", w.tasks_at(&tip));
    let theirs = l7r_records::features::tasks::all_text_at(&w.root, &tip, "901");
    assert!(
        l7r_records::features::tasks::archived(&theirs, "T03"),
        "{theirs}"
    );
    let kept = git(&w.root, &["for-each-ref", "refs/l7r/hand-in/"]);
    assert_eq!(kept, "");
}

// 494 T61: T01's work handed in, its tree's release drops the free clean trees past the builder count - their build caches held the
// disk the next gate's floor asks for (batch lane-604, 2026-12-19) - and T01's own tree, within the count, stays warm in the pool.
#[test]
fn a_hand_in_s_release_drops_the_free_trees_past_the_builder_count() {
    use l7r_base::builder_pool::{self, Tree};
    let w = World::new("flow-shed");
    let beside = |name: &str| w.root.parent().unwrap().join(name);
    let mut trees = builder_pool::read_all(&w.common);
    // T01's tree and more at work than any count recorded (a command reads its own directory's, here this repository's); the last
    // is free, clean, at `staging`'s tip
    for n in 10..60 {
        let tree = beside(&format!("flow-at-work-{n}"));
        std::fs::create_dir_all(&tree).unwrap();
        trees.push(Tree {
            tree,
            feature: super::FEATURE.to_owned(),
            tasks: vec![format!("T{n}")],
            since: String::new(),
        });
    }
    let spare = beside("flow-spare-494-t61");
    let at = spare.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    trees.push(Tree {
        tree: spare.clone(),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let said = w.hand_in();
    handed(&said);
    assert!(!spare.exists(), "{}", said.stdout);
    assert!(w.tree.is_dir());
    let pool = builder_pool::read(&w.common);
    assert!(pool.iter().all(|t| t.tree != spare));
    assert!(pool.iter().any(|t| t.tree == w.tree && t.free()));
}

// `staging` holding the `checks` crate's manifest, FLOW_RULE and an older test stating no rule, the gate's tools `tool` there; the
// pool tree brought to it.
fn with_checks(tag: &str, tool: &str) -> World {
    let w = World::new(tag);
    let own = "docs/process/FLOW_RULE";
    let card = "the summary\n\n- `bites`: it bites.\n";
    put(&w.root, &format!("{own}/CLAUDE.md"), card);
    put(&w.root, &format!("{own}/why.md"), "Why.\n");
    put(&w.root, &format!("{own}/ident.json"), "{}\n");
    put(&w.root, STATED, OLDER);
    let manifest = "[package]\nname = \"l7r_gate_checks\"\n";
    put(&w.root, "rust/gate/crates/checks/Cargo.toml", manifest);
    l7r_gate_core::write_executable(&w.root.join(super::TOOL), tool);
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ident and the checks"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    w
}

const STATED: &str = "rust/a/src/q/tests.rs";
const OLDER: &str = "#[test]\nfn an_older_case() {}\n";
const CHECK: &str = "rust/gate/crates/checks/src/reader.rs";

// The tree's own build, refusing the one check a hand-in asks of it only where the work changes a check.
const REFUSES: &str =
    "#!/bin/sh\n[ \"$2\" = process-idents ] || exit 0\necho 'the own build refuses it'\nexit 1\n";

// 495 T16: a hand-in whose work changes a check it is asked is judged by its own tree's build, which passes it, never by the
// hand-in's older reader. Red on the old code: 490 T96's tree (2026-12-19), its 10 baseline rows refused by the coordinator's build.
#[test]
fn a_hand_in_that_changes_a_check_is_passed_by_its_own_tree_s_build() {
    let w = with_checks("flow-hand-in-own-check", "#!/bin/sh\nexit 0\n");
    let new = "\n// Asserts FLOW_RULE.bites.\n#[test]\nfn a_new_case() {}\n";
    put(&w.tree, STATED, &format!("{OLDER}{new}"));
    put(&w.tree, CHECK, "fn reads_more() {}\n");
    handed(&w.hand_in());
    let changed = w.changed(&w.tip(STAGING));
    assert!(changed.contains(&CHECK.to_owned()), "{changed:?}");
}

// 495 T16: ...and refused by it where it refuses, nothing committed, though the hand-in's own reader finds nothing; a hand-in that
// changes no check never asks that build. Red on the old code: the first was handed in.
#[test]
fn a_hand_in_that_changes_a_check_is_refused_by_its_own_tree_s_build() {
    let w = with_checks("flow-hand-in-own-refusal", REFUSES);
    let was = w.tip(STAGING);
    put(&w.tree, CHECK, "fn reads_more() {}\n");
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let why = "the own build refuses it";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    handed(&with_checks("flow-hand-in-no-check", REFUSES).hand_in());
}

// 497 T20: a hand-in whose work changes the lists' writer (a source of the `checks` crate) has its idents' `refs.json` written by
// its own tree's build, and its commit carries them as that build wrote them - never as the hand-in's older writer would. Seen
// wrong: 495 T45's hand-in (2026-12-19), 797 lines naming a `specs/` file put back into 19 lists by the coordinator's build.
#[test]
fn a_hand_in_that_changes_the_lists_writer_has_them_written_by_its_own_tree_s_build() {
    let refs = "docs/process/FLOW_RULE/refs.json";
    let tool = format!(
        "#!/bin/sh\n[ \"$3\" = --refresh-work ] || exit 0\necho '{{\"by\": \"the own build\"}}' > \"$5/{refs}\"\necho 'check-process-idents: written: {refs}'\n"
    );
    let w = with_checks("flow-hand-in-own-writer", &tool);
    put(&w.tree, CHECK, "fn writes_otherwise() {}\n");
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let changed = w.changed(&tip);
    assert!(changed.contains(&refs.to_owned()), "{changed:?}");
    let held = git(&w.root, &["show", &format!("{tip}:{refs}")]);
    assert_eq!(held, "{\"by\": \"the own build\"}");
}

// 501 T75: a hand-in whose work changes the lists' writer and whose swap is lost to a filing asks its tree's tool for the lists once: the
// carry onto the filing's tip builds and scans nothing again. Seen wrong: 501 T09's (2026-12-22), carried four times in 25 minutes,
// `staging` moved again under each.
#[test]
fn a_hand_in_whose_swap_a_filing_took_writes_its_lists_once() {
    // the tool, asked for the lists, says so and has a filing move `staging`
    let tool = "#!/bin/sh\n[ \"$3\" = --refresh-work ] || exit 0\ncd \"$5\"\necho asked >> \"$(git rev-parse --git-common-dir)/asked\"\ngit update-ref refs/heads/staging refs/l7r/test/filing\n";
    let w = with_checks("flow-hand-in-lists-once", tool);
    let was = w.tip(STAGING);
    put(&w.root, "specs/900-filed.md", "a filing\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a filing"]);
    let filing = git(&w.root, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", "refs/l7r/test/filing", &filing]);
    git(&w.root, &["reset", "-q", "--hard", &was]);
    put(&w.tree, CHECK, "fn writes_otherwise() {}\n");
    let said = w.hand_in();
    handed(&said);
    let carried = "(carried onto its new tip 1 time(s) after a lost swap)";
    assert!(said.stdout.contains(carried), "{}", said.stdout);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{STAGING}^")]), filing);
    let asked = std::fs::read_to_string(w.common.join("asked")).unwrap();
    assert_eq!(asked, "asked\n");
}

// 495 T35: a hand-in that changes a check's source in its comments alone asks no build of its own tree, whose tool would refuse it:
// the checks are the ones the hand-in's own reader holds.
#[test]
fn a_hand_in_of_comments_alone_in_a_check_asks_no_build() {
    let w = with_checks("flow-hand-in-comments", REFUSES);
    put(&w.root, CHECK, "// one\nfn reads() {}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the check"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.tree, CHECK, "// two\n// three\nfn reads() {}\n");
    handed(&w.hand_in());
    let changed = w.changed(&w.tip(STAGING));
    assert!(changed.contains(&CHECK.to_owned()), "{changed:?}");
}

// 494 T86: a hand-in that ended logs its task's line of the usage log - unknown where no home is set, the hand-in standing all the
// same - and one refused, or work only brought onto `staging`, logs none.
#[test]
fn a_hand_in_that_ended_logs_its_task_s_usage_line_and_a_refused_one_none() {
    let w = World::new("flow-hand-in-usage");
    let log = || {
        std::fs::read_to_string(w.common.join("l7r-events/usage/usage.jsonl")).unwrap_or_default()
    };
    let args = ["T01".to_owned(), "900".to_owned()];
    let refused = l7r_gate_land::hand_in_with(&args, &w.tree, &|_| String::new());
    assert_ne!(refused.code, 0);
    put(&w.tree, WORK, "the flow's work\n");
    let bring = |n: &str| if n == "ONTO_STAGING" { "1" } else { "" }.to_owned();
    let brought = l7r_gate_land::hand_in_with(&args, &w.tree, &bring);
    assert_eq!(brought.code, 0, "{}", brought.stderr);
    assert_eq!(log(), "");
    handed(&w.hand_in());
    let text = log();
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap_or_default();
    assert_eq!(line["feature"], "900");
    assert_eq!(line["tasks"], serde_json::json!(["T01"]));
    assert_eq!(line["percent"], "unknown");
    for key in ["turns", "tokens", "parts", "activity", "minutes", "builds"] {
        assert_eq!(line[key], "unknown", "{key}");
    }
}

// 494 T87: the line says what the task went on, read from its builder's transcript under the hand-in's home.
#[test]
fn a_hand_in_s_usage_line_says_what_its_task_went_on() {
    let w = World::new("flow-hand-in-usage-parts");
    let home = w.common.join("home");
    let row = |kind: &str, message: serde_json::Value| {
        serde_json::json!({"type": kind, "timestamp": "2026-12-19T10:00:00Z", "message": message})
            .to_string()
    };
    let brief = "BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE=/t";
    let usage = serde_json::json!({"input_tokens": 2, "output_tokens": 3});
    let said = [
        row("user", serde_json::json!({"content": brief})),
        row(
            "assistant",
            serde_json::json!({"id": "m", "model": "opus", "content": [], "usage": usage}),
        ),
    ];
    put(&home, ".claude/projects/-diagram/s.jsonl", &said.join("\n"));
    put(&w.tree, WORK, "the flow's work\n");
    let var = |n: &str| match n {
        "MSG" => "900 T01: the flow's work\n\nDecisions: none".to_owned(),
        "HOME" => home.display().to_string(),
        _ => String::new(),
    };
    let args = ["T01".to_owned(), "900".to_owned()];
    handed(&l7r_gate_land::hand_in_with(&args, &w.tree, &var));
    let text = std::fs::read_to_string(w.common.join("l7r-events/usage/usage.jsonl")).unwrap();
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["tokens"]["total"], 5);
    assert_eq!(line["parts"][0]["agent"], "builder");
    assert_eq!(line["activity"]["words alone"]["turns"], 1);
    assert_eq!(line["minutes"]["unattributed"], 0.0);
}

// 494 T79 (the 496 T31 shape, 0f8776f15a, 2026-12-19): the task's plan section, CLEAR at review-tier `builder`, says another filed task
// was built inside it (`Built here: T02 - ...`), and MSG says nothing of it. The one commit ticks both, T02's box saying where it was
// built and its stub gone, with no session step. Red before T79: T02 stood open after the promotion, until a session's `make tick`.
#[test]
fn a_hand_in_ticks_the_task_its_clear_plan_section_names_as_built_here() {
    let w = World::new("flow-hand-in-built-here");
    let by = l7r_lane::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-19T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::REVIEW_TIER, "builder", by).unwrap();
    let stub = l7r_gate_plan::plan::template::stubs("T02")[1].clone();
    let plan = format!("# Plan - feature 900, the flow test's feature\n\n## T01 the flow's first task\n\nBuilt here: T02 - the same work, which it absorbed\n\n### T01 Approach (checklist part A)\n\n1. **one** answered\n\n{stub}");
    put(&w.tree, &format!("{SPEC}/plan.md"), &plan);
    let mut blocks = serde_json::Map::new();
    for (key, text, _) in l7r_base::plan_text::blocks(&plan) {
        let sha = l7r_base::sha256::hex(text.as_bytes());
        let entry = serde_json::json!({"verdict": "CLEAR", "sha256": sha, "text": text});
        blocks.insert(key, entry);
    }
    let section = l7r_base::plan_text::task_sections(&plan)["T01"].clone();
    let sha = l7r_base::sha256::hex(section.as_bytes());
    let review = serde_json::json!({"feature": "900-flow", "blocks": blocks,
        "tasks": {"T01": {"verdict": "CLEAR", "section_sha256": sha, "section_text": section}}});
    let record = format!("{SPEC}/plan-review.json");
    put(&w.tree, &record, &format!("{review}\n"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert!(w.ticked_at(&tip, "T01"), "{}", w.tasks_at(&tip));
    assert!(w.ticked_at(&tip, "T02"), "{}", w.tasks_at(&tip));
    assert!(w.tasks_at(&tip).contains(" built inside T01"));
    let body = git(&w.root, &["log", "-1", "--format=%B", &tip]);
    assert!(
        body.contains("Built here: T02 - as T01's plan section says\n"),
        "{body}"
    );
    assert!(w.promote());
    assert!(w.ticked_at(&w.tip(DEVELOP), "T02"));
}

// 494 T53 (496 T06, 2026-12-18): another git process holds `staging`'s lock as the hand-in moves it. The move waits for the lock, and
// the one hand-in lands. The lock is let go half a second after the hand-in's own commit stands, past git's default wait of 0.1 s.
#[test]
fn a_hand_in_waits_out_a_lock_another_process_holds_on_staging() {
    let w = World::new("flow-hand-in-lock");
    let was = w.tip(STAGING);
    let lock = w.common.join("refs/heads/staging.lock");
    std::fs::write(&lock, "").unwrap();
    let (said, unmoved) = std::thread::scope(|s| {
        let holder = s.spawn(|| {
            let began = std::time::Instant::now();
            let pause = std::time::Duration::from_millis(20);
            while !w.ticked_at(&git(&w.tree, &["rev-parse", "HEAD"]), "T01")
                && began.elapsed().as_secs() < 60
            {
                std::thread::sleep(pause);
            }
            std::thread::sleep(pause * 25);
            let at = w.tip(STAGING);
            std::fs::remove_file(&lock).unwrap();
            at
        });
        (w.hand_in(), holder.join().unwrap())
    });
    handed(&said);
    assert_eq!(unmoved, was);
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    assert!(w.ticked_at(&tip, "T01"));
}

// 494 T54: T01 moves a module into another crate, its paths alone changed, while `staging` deletes it at the old path; the builder
// keeps the deletion and the resumed hand-in goes onto `staging`. Red on the old code: the resume refused the moved copy as the
// work's own file dropped (494 T40's hand-in, 2026-12-19).
#[test]
fn a_hand_in_that_moved_a_file_staging_deleted_is_handed_in_without_it() {
    let w = World::new("flow-hand-in-moved-deleted");
    let (old, new) = ("rust/a/src/q/kept.rs", "rust/b/src/q/kept.rs");
    let rest: String = (0..20).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "// Line {n}.");
        folded
    });
    let text = |krate: &str| {
        format!("{rest}// The module the split moves.\npub fn kept(line: &str) -> bool {{\n    {krate}::brief::mechanism(line)\n}}\n")
    };
    let on_staging = |subject: &str| {
        git(&w.root, &["add", "-A"]);
        git(&w.root, &["commit", "-qm", subject]);
        git(&w.root, &["update-ref", STAGING, "HEAD"]);
    };
    put(&w.root, old, &text("crate"));
    on_staging("the module");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    git(&w.root, &["rm", "-q", "--", old]);
    on_staging("the module retired");
    git(&w.tree, &["rm", "-q", "--", old]);
    put(&w.tree, new, &text("l7r_lane"));
    let stopped = w.hand_in();
    assert_ne!(stopped.code, 0, "{}", stopped.stdout);
    assert!(stopped.stderr.contains(new), "{}", stopped.stderr);
    git(&w.tree, &["rm", "-q", "--", new]);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert!(w.ticked_at(&tip, "T01"), "{}", w.tasks_at(&tip));
    let held = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", &tip, "--", old, new],
    );
    assert_eq!(held, "");
}

// 494 T68: a task ticked on `staging` while this tree was held comes back by no road - its unfilled stub, which the tree's own
// roll-over had moved into a new part of the plan, is in neither the open plan nor the archive. Red on d8e8df374a's code: the part
// came in whole, as 496 T31's did on T11's hand-in (7dad9b153a).
#[test]
fn a_hand_in_whose_tree_rolled_the_plan_over_brings_back_no_ticked_task_s_stub() {
    use l7r_records::features::archive::plan_parts::{END, MARK};
    let w = World::new("flow-hand-in-stub-back");
    let stub = l7r_gate_plan::plan::template::stubs("T02")[1].clone();
    let plan = format!("{SPEC}/plan.md");
    let head = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n\n";
    let other = w.root.parent().unwrap().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let staged = |subject: &str| {
        git(&other, &["add", "-A"]);
        git(&other, &["commit", "-qm", subject]);
        let sha = git(&other, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
    };
    put(&other, &plan, &format!("{head}{stub}"));
    staged("900 T02 filed");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    // T02 built and ticked on `staging`: its box and its filled section archived
    let tasks = std::fs::read_to_string(other.join(SPEC).join("tasks.md")).unwrap();
    let boxed = tasks.lines().find(|l| l.contains("T02 ")).unwrap();
    let done = boxed.replace("- [ ]", "- [x]");
    let left = tasks.replace(&format!("{boxed}\n"), "");
    put(&other, &format!("{SPEC}/tasks.md"), &left);
    let archived = format!("# Done\n\n{done}\n");
    put(&other, &format!("{SPEC}/tasks-done.md"), &archived);
    put(&other, &plan, head);
    let built = "# Plan, done\n\n### T02 (the fix)\n\nBuilt.\n";
    put(&other, &format!("{SPEC}/plan-done.md"), built);
    staged("900 T02 built and ticked");
    // T01's tree, at the older tip, rolled the plan over
    let listed = format!("{head}{MARK}\n- `plan/01-t02.md`\n{END}\n");
    put(&w.tree, &plan, &listed);
    let part = format!("{SPEC}/plan/01-t02.md");
    put(&w.tree, &part, &format!("<!-- Part 1 -->\n\n{stub}"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let held = git(&w.root, &["grep", "-h", "### T02", &tip, "--", SPEC]);
    assert_eq!(held, "### T02 (the fix)");
    assert!(!w.changed(&tip).contains(&part));
}

// 497 T24: T01 takes the `specs/` entries out of an ident's generated list as `staging` has already, while the list's other lines moved
// on there; the pick merges it to `staging`'s own text and the hand-in goes on. Red on the old code: NOT VERIFIED on the list (494
// T84's closing half, 2026-12-19).
#[test]
fn a_hand_in_whose_generated_list_staging_has_already_changed_the_same_way_is_handed_in() {
    let w = World::new("flow-hand-in-same-list");
    let refs = "docs/process/FLOW_RULE/refs.json";
    let list = |files: &[&str]| {
        let each: Vec<String> = files
            .iter()
            .map(|f| format!("    {{\n      \"file\": \"{f}\"\n    }}"))
            .collect();
        format!("{{\n  \"rules\": [\n{}\n  ]\n}}\n", each.join(",\n"))
    };
    let on_staging = |text: &str| {
        put(&w.root, refs, text);
        git(&w.root, &["add", "-A"]);
        git(&w.root, &["commit", "-qm", "the list"]);
        git(&w.root, &["update-ref", STAGING, "HEAD"]);
    };
    on_staging(&list(&["a", "b", "c", "d", "specs/1", "specs/2"]));
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let now = list(&["0", "00", "000", "a", "b", "c", "d"]);
    on_staging(&now);
    put(&w.tree, refs, &list(&["a", "b", "c", "d"]));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert!(w.ticked_at(&tip, "T01"), "{}", w.tasks_at(&tip));
    assert_eq!(
        git(&w.root, &["show", &format!("{tip}:{refs}")]),
        now.trim_end()
    );
}

// 495 T60: a conversion's hand-in is asked the scope its close-out asks (`make procedure-close`): a code change outside the decision's
// comments is refused by name, nothing committed, while its builder can still take it out; the rest - a test's
// `Asserts` line - goes on to `staging`, its box left open for the close-out. Red on the old code: trials 7 and 8 were each refused
// after 30 to 45 review agents had run.
#[test]
fn a_conversion_s_hand_in_out_of_its_scope_is_refused_by_name() {
    let w = World::new("flow-hand-in-scope");
    let procedure = "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n";
    let tests = "rust/a/src/q/tests.rs";
    let code = "rust/a/src/far.rs";
    let tagged = format!("{SPEC}/tasks.md");
    let tasks = w.tasks_at(STAGING).replace(
        "- [ ] T01 ",
        "- [ ] T01 [procedure: conv] `FLOW_RULE` converted: ",
    );
    put(&w.root, "docs/process/procedures/conv.md", procedure);
    let card = "the summary\n\n- `bites`: it bites.\n";
    put(&w.root, "docs/process/FLOW_RULE/CLAUDE.md", card);
    put(&w.root, "docs/process/FLOW_RULE/why.md", "Why.\n");
    put(&w.root, "docs/process/FLOW_RULE/ident.json", "{}\n");
    put(&w.root, tests, "// a case\n#[test]\nfn a_case() {}\n");
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    put(&w.root, code, "fn far() {}\n");
    put(&w.root, &tagged, &format!("{tasks}\n"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the conversion filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let was = w.tip(STAGING);
    let hand_in = || {
        let args = ["T01".to_owned(), "900".to_owned()];
        let msg = "900 T01: FLOW_RULE converted\n\nLeaves open: T01\n\nDecisions: none";
        let var = |name: &str| match name {
            "MSG" => msg.to_owned(),
            _ => String::new(),
        };
        l7r_gate_land::hand_in_with(&args, &w.tree, &var)
    };
    let stated = "// Asserts FLOW_RULE.bites.\n#[test]\nfn a_case() {}\n";
    put(&w.tree, tests, stated);
    put(&w.tree, code, "fn far() { 1; }\n");
    let said = hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr.contains(&format!("{code} is outside")),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains(tests), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    // answered: the code change taken out
    put(&w.tree, code, "fn far() {}\n");
    handed(&hand_in());
    let tip = w.tip(STAGING);
    let changed = w.changed(&tip);
    assert!(changed.contains(&tests.to_owned()), "{changed:?}");
    assert!(!changed.contains(&code.to_owned()), "{changed:?}");
    assert!(!w.ticked_at(&tip, "T01"));
}

// CASE: A FLOW TEST'S HAND-IN RUNS ITS WORLD'S TOOLS ALONE, WHATEVER TREE ITS PROCESS NAMES (497 T12). The world's own case run again
// in a process whose `L7R_GATE_TREE` names a tree whose launcher says it was called, as a test binary run by hand from a gate's shell
// has it. Red on the old code: the hand-in ran that launcher, which under a real tree builds the tool - and, its test ended, stood on
// in the deleted world holding a compiler token (three of them, 2026-12-19).
#[test]
fn a_hand_in_runs_its_world_s_tools_whatever_tree_the_process_names() {
    let dir = l7r_base::tempdir::TempDir::new("flow-hand-in-tools");
    let called = dir.join("called");
    std::fs::create_dir_all(dir.join("scripts/gates")).unwrap();
    let says = format!("#!/bin/sh\necho \"$*\" >> '{}'\n", called.display());
    l7r_gate_core::write_executable(&dir.join(super::TOOL), &says);
    let case = "flow::tests::the_world_hands_in_onto_staging_and_promotes_onto_develop";
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", case])
        .env("L7R_GATE_TREE", dir.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(said.contains("1 passed"), "{said}");
    let asked = std::fs::read_to_string(&called).unwrap_or_default();
    assert_eq!(asked, "");
}

// CASE: A DOCS TASK BRIEFED AND NEVER STARTED HANDS IN (494 T73). Its filing checklist stands in place of its plan review, and its
// brief's line of the pool's log is its start: no brief names `make task-start`. Red on the old code: the hand-in refused it for
// want of that start (496 T33, 2026-12-19). It writes no start of its own, and the promotion takes it.
#[test]
fn a_docs_task_briefed_and_never_started_hands_in() {
    let w = World::new("flow-hand-in-briefed-docs");
    let section = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n\n### T01 (the flow's first task)\n\n### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";
    put(&w.tree, &format!("{SPEC}/plan.md"), section);
    let was = w.tip(STAGING);
    // its own work a document alone, where the world's is a note the checklist reads as code
    let doc = "docs/process/flow-notes.md";
    put(&w.tree, doc, "the flow's words\n");
    let hand_in = || {
        let args = ["T01".to_owned(), super::FEATURE.to_owned()];
        let msg = |name: &str| match name {
            "MSG" => super::MSG.to_owned(),
            _ => String::new(),
        };
        l7r_gate_land::hand_in_with(&args, &w.tree, &msg)
    };
    // no brief and no start: refused, as before
    let said = hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let no_start = "has no `make task-start`";
    assert!(said.stderr.contains(no_start), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    // as `make builder-brief` logs it
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let tree = w.tree.display();
    writeln!(text, "{{\"utc\":\"2026-12-13T00:00:00Z\",\"event\":\"brief\",\"tree\":\"{tree}\",\"detail\":\"900 T01\",\"kind\":\"fix\",\"tier\":\"develop-to-main\"}}").unwrap();
    std::fs::write(&log, text).unwrap();
    handed(&hand_in());
    let tip = w.tip(STAGING);
    assert!(w.changed(&tip).contains(&doc.to_owned()));
    assert!(w.ticked_at(&tip, "T01"));
    assert!(!w.common.join("task-starts.jsonl").exists());
    assert!(w.promote());
    assert!(w.ticked_at(&w.tip(DEVELOP), "T01"));
}

// 494 T81: T02's hand-in keeps its commit on its task branch while T01's runs - T01's, which read that branch at its start, leaves
// it there. The loss seen 2026-12-19: 495 T23's hand-in deleted `task/494-T49` by name alone, and the next handout redid the work.
#[test]
fn a_hand_in_leaves_the_commit_another_kept_on_its_branch_meanwhile() {
    let w = World::new("flow-hand-in-beside");
    let branch = "refs/heads/task/900-T02";
    let start = w.tip("HEAD");
    git(&w.root, &["update-ref", branch, &start]);
    let msg = "900 T02: its build half";
    let half = git(
        &w.root,
        &["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", msg],
    );
    // T02's hand-in, landing in T01's first pass: the gate's stand-in moves the branch
    let root = w.root.display();
    let script = format!("#!/bin/sh\ngit -C '{root}' update-ref {branch} {half}\n");
    l7r_gate_core::write_executable(&w.root.join(super::TOOL), &script);
    git(&w.root, &["commit", "-qam", "the gate's stand-in"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    handed(&w.hand_in());
    assert_eq!(w.tip(branch), half);
}

// 499 T07 (497 T90, 2026-12-20): the hand-in stops on a code conflict with the plan review record unmerged beside it, and the
// builder's round 2 is recorded there (`make plan-verdict`) before the next `make builder-done`. Its CLEAR is what the tick reads,
// and the other side's entry stands: before T07 the resume merged the index's sides alone and the tick refused T01 as unreviewed.
#[test]
fn a_review_recorded_while_the_hand_in_s_conflict_stood_is_the_one_its_tick_reads() {
    let w = World::new("flow-hand-in-late-review");
    let by = l7r_lane::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-20T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::REVIEW_TIER, "builder", by).unwrap();
    let path = format!("{SPEC}/plan-review.json");
    // the record both start from, then another task's review and code on staging meanwhile
    put(&w.root, &path, "{\"feature\": \"900-flow\"}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a record"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let other = serde_json::json!({"blocks": {}, "tasks": {"T02": {"verdict": "CLEAR", "reviewed": "2026-12-20"}}});
    put(&w.root, "a.txt", "theirs\n");
    put(&w.root, &path, &format!("{other}\n"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "another's"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let plan = "# Plan - feature 900, the flow test's feature\n\n## T01 the flow's first task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered\n";
    put(&w.tree, &format!("{SPEC}/plan.md"), plan);
    put(&w.tree, "a.txt", "mine\n");
    let section = l7r_base::plan_text::task_sections(plan)["T01"].clone();
    let reviewed = |verdict: &str| {
        let mut blocks = serde_json::Map::new();
        for (key, text, _) in l7r_base::plan_text::blocks(plan) {
            let sha = l7r_base::sha256::hex(text.as_bytes());
            let entry =
                serde_json::json!({"verdict": verdict, "sha256": sha, "reviewed": "2026-12-20"});
            blocks.insert(key, entry);
        }
        let sha = l7r_base::sha256::hex(section.as_bytes());
        let task = serde_json::json!({"verdict": verdict, "section_sha256": sha, "reviewed": "2026-12-20"});
        (blocks, task)
    };
    let (blocks, task) = reviewed("BLOCKED");
    let first = serde_json::json!({"blocks": blocks, "tasks": {"T01": task}});
    put(&w.tree, &path, &format!("{first}\n"));
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let status = git(&w.tree, &["status", "--porcelain"]);
    assert!(status.contains(&format!("UU {path}")), "{status}");
    // round 2, into the record as it stands in the tree
    let text = std::fs::read_to_string(w.tree.join(&path)).unwrap();
    let mut now: serde_json::Value = serde_json::from_str(&text).unwrap();
    let (blocks, task) = reviewed("CLEAR");
    now["blocks"] = blocks.into();
    now["tasks"]["T01"] = task;
    put(&w.tree, &path, &format!("{now}\n"));
    put(&w.tree, "a.txt", "theirs\nmine\n");
    git(&w.tree, &["add", "--", "a.txt"]);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert!(w.ticked_at(&tip, "T01"), "{}", w.tasks_at(&tip));
    let record = git(&w.root, &["show", &format!("{tip}:{path}")]);
    assert!(
        record.contains("\"T02\"") && !record.contains("BLOCKED"),
        "{record}"
    );
}

// 501 T73: a hand-in that moves `staging` starts the look that builds its tools into the store, once, at the tip it left: a repair's
// tree made there finds them. Seen wrong: r682's (2026-12-21), a tip no look took, its tree 12 minutes building `l7r-gate`.
#[test]
fn a_hand_in_starts_the_shared_build_of_staging_s_new_tip() {
    let w = World::new("flow-hand-in-tools-look");
    let looks = w.common.join("looks");
    put(
        &w.coordinator,
        "scripts/hooks/lib/tool-source.sh",
        &format!(
            "echo \"$1 $(git -C \"$2\" rev-parse staging)\" >> '{}'\n",
            looks.display()
        ),
    );
    put(&w.common, l7r_gate_land_base::tools_look::STAND_IN, "");
    put(&w.tree, "rust/a/src/new.rs", "fn new() {}\n");
    handed(&w.hand_in());
    let said = std::fs::read_to_string(&looks).unwrap();
    assert_eq!(said, format!("check {}\n", w.tip(STAGING)));
}
