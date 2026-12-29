// A plan round is bundled and ruled in the tree that the pool's registry says holds its task. Read in the session's tree, whose plan
// may hold only the task's unfilled stub and another task's rounds, the arbiter would rule on the stub and never see the section
// that its builder wrote.

use karo_gate_core::ci::fixtures::plan_files;
use std::path::{Path, PathBuf};

use karo_check_rounds::checks::arbiter::rulings_of;
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::home::{accept, checkout, git_in, owed_at, tasks};
use super::{owe, own, record_batch, rule_file, run};

const ROUND: &str = "round:spec-fidelity|plan:489-next#T78@3";
const SECTION: &str = "# p\n\n### T78 the runner's wake\n\nthe written section\n";

fn review(verdicts: &[(&str, &str)]) -> String {
    let rows: Vec<Value> = verdicts
        .iter()
        .map(|(block, v)| json!({"blocks": [block], "verdict": v, "reviewed": "2026-12-19", "decisions": [{"id": "D1", "class": "narrowing", "summary": format!("{block} {v}"), "why": "w"}]}))
        .collect();
    json!({ "block_reviews": rows }).to_string()
}

// [`checkout`] with builder tree `b1` holding a task, T78: its section and two BLOCKED rounds there, the stub and another task's one
// CLEAR round in the coordinator's tree, the round owed. `(held, main checkout, coordinator, b1)`.
fn t78(tag: &str) -> (karo_os::tempdir::Held<PathBuf>, PathBuf, PathBuf, PathBuf) {
    let (held, m, coord) = checkout(tag);
    git_in(&m, &["worktree", "add", "-q", "--detach", ".worktrees/b1"]);
    let b1 = m.join(".worktrees/b1");
    let [_, stub, ..] = crate::plan::template::stubs("T78");
    for (tree, plan, rounds) in [
        (
            &coord,
            format!("# p\n\n{stub}"),
            review(&[("### T70 another", "CLEAR")]),
        ),
        (
            &b1,
            SECTION.to_owned(),
            review(&[
                ("### T78 the runner's wake", "BLOCKED"),
                ("### T78 the runner's wake", "BLOCKED"),
                ("### T70 another", "CLEAR"),
            ]),
        ),
    ] {
        let d = tree.join("specs/open/features/489-next");
        std::fs::create_dir_all(&d).unwrap();
        tasks(&d, "- [ ] T70 another\n- [ ] T78 the runner's wake\n");
        plan_files(&d, plan);
        karo_records::features::testkit::review(&d, rounds);
    }
    hold(&m, &b1, &["T78"]);
    owe(
        &m,
        &json!({ROUND: {"kind": "round", "unit": "spec-fidelity|plan:489-next#T78", "feature": "489-next", "t": 1}}),
    );
    (held, m, coord, b1)
}

// The pool's registry with `b1` holding 489's `held` (none: free), the coordinator's entry kept.
fn hold(m: &Path, b1: &Path, held: &[&str]) {
    let common = m.join(".git");
    let mut trees = builder_pool::read_all(&common);
    trees.retain(|t| t.tree != b1);
    trees.push(Tree {
        tree: b1.to_path_buf(),
        feature: "489".to_owned(),
        tasks: held.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    });
    builder_pool::write(&common, &trees).unwrap();
}

fn bundled(tree: &Path, trigger: &str, more: &[&str]) -> (crate::Reply, String) {
    let out = tree.join("bundle");
    let (root, to) = (
        tree.to_string_lossy().into_owned(),
        out.to_string_lossy().into_owned(),
    );
    let mut args = vec!["bundle", trigger, "--root", &root, "--out", &to];
    args.extend(more);
    let r = run(tree, &args);
    let text = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap_or_default();
    (r, text)
}

#[test]
fn a_plan_round_is_bundled_from_the_builder_s_tree_that_holds_its_task() {
    let (_held, _m, coord, b1) = t78("t63-bundle");
    let (r, manifest) = bundled(&coord, ROUND, &[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    for said in [
        format!("Clone root (for `make arbiter-ruled`): {}", b1.display()),
        format!(
            "Tree read: {}, the builder's tree that holds the task",
            b1.display()
        ),
        "### Round 2: BLOCKED".to_owned(),
    ] {
        assert!(manifest.contains(&said), "{said}\n{manifest}");
    }
    assert!(
        !manifest.contains("T70 another CLEAR"),
        "another task's round is none of T78's: {manifest}"
    );
    let edits = std::fs::read_to_string(coord.join("bundle/edits.diff")).unwrap_or_default();
    assert!(!edits.contains("<why:"), "{edits}");
}

// The bundle counts the rounds its trigger counted. It would else say 0 of 0 beside a round 3, read from the pair guard's file, which
// keeps no plan or spec review; a stub's round is in neither count, and a record longer than the guard's count says why.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
#[test]
fn a_plan_round_s_bundle_counts_what_its_trigger_counted() {
    let (_held, m, coord, b1) = t78("s999-count");
    std::fs::write(m.join(".git/review-rounds.json"), "{}").unwrap();
    let pointer = karo_os::tooling_home::pointer(&b1);
    std::fs::create_dir_all(pointer.parent().unwrap()).unwrap();
    std::fs::write(
        &pointer,
        r#"{"feature_directory": "specs/open/features/489-next"}"#,
    )
    .unwrap();
    let stub = format!("### T78 {}", karo_os::plan_text::STUB_TITLE);
    let own = "### T78 the runner's wake";
    let rounds = |rows: &[(&str, &str)]| {
        karo_records::features::testkit::review(
            &b1.join("specs/open/features/489-next"),
            review(rows),
        );
        bundled(&coord, ROUND, &[]).1
    };
    let two = rounds(&[(&stub, "CLEAR"), (own, "BLOCKED"), (own, "BLOCKED")]);
    let said = "The trigger is round 3: the review-round guard counted 2 before it. T78's record, listed above, holds 2. ";
    assert!(two.contains(said), "{two}");
    assert!(!two.contains("of the 0 kept"), "{two}");
    let three = rounds(&[(own, "CLEAR"), (own, "BLOCKED"), (own, "BLOCKED")]);
    assert!(three.contains("holds 3; the guard leaves out"), "{three}");
    let spec = bundled(&coord, "round:spec-fidelity|489-next#1@6", &[]).1;
    let said = "The trigger is round 6: the review-round guard counted 5 before it in pass 1 of the spec review.";
    assert!(
        spec.contains(said) && !spec.contains("of the 0 kept"),
        "{spec}"
    );
}

// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_plan_round_is_ruled_in_the_builder_s_tree_that_holds_its_task() {
    let (_held, m, coord, b1) = t78("t63-ruled");
    let file = rule_file(&coord, "a.json", &accept());
    let r = run(&coord, &["ruled", ROUND, &file, "--as", "round-arbiter"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains(&format!(
            "recorded in specs/open/features/489-next/tasks/F489.T78.md of {}",
            b1.display()
        )),
        "{}",
        r.stdout
    );
    assert!(
        r.stdout.contains("of T78's section recorded CLEAR"),
        "{}",
        r.stdout
    );
    assert!(rulings_of(&b1.join("specs/open/features/489-next")).contains_key(ROUND));
    assert!(rulings_of(&coord.join("specs/open/features/489-next")).is_empty());
    assert_eq!(owed_at(&m.join(".git")), json!({}));
    // ruled there, so asked again from any tree it is already ruled, alone or in a batch
    let again = run(&coord, &["ruled", ROUND, &file, "--as", "round-arbiter"]);
    assert!(again.stderr.contains("already ruled"), "{}", again.stderr);
    let batch = json!({"ruling": "continue", "why": "w", "triggers": [ROUND]});
    super::refused(
        record_batch(&own(&coord), &batch, "round-arbiter", None),
        "already ruled",
    );
}

// An ask about the plan review (`REVIEW=plan`) naming a held task is that tree's too.
#[test]
fn a_plan_ask_naming_a_held_task_is_bundled_and_ruled_there() {
    let (_held, m, coord, b1) = t78("t63-ask");
    let ask = "ask:489-t78-third-round";
    owe(
        &m,
        &json!({ask: {"kind": "ask", "unit": "", "feature": "489-next", "review": "plan", "detail": "is T78's plan review round worth it", "t": 1}}),
    );
    let (r, manifest) = bundled(&coord, ask, &[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        manifest.contains(&format!("Tree read: {}", b1.display())),
        "{manifest}"
    );
    let file = rule_file(
        &coord,
        "c.json",
        &json!({"ruling": "continue", "why": "w", "what": "look again"}),
    );
    let r = run(&coord, &["ruled", ask, &file, "--as", "round-arbiter"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .contains(&format!("tasks/F489.T78.md of {}", b1.display())),
        "{}",
        r.stdout
    );
    assert!(rulings_of(&b1.join("specs/open/features/489-next")).contains_key(ask));
}

// A held task's short record is refused whatever reason is given: its builder can still write the section and ask its rounds, so a
// `MISSING_OK=` there would put an unwritten stub to the arbiter.
#[test]
fn a_held_task_s_short_record_is_refused_whatever_the_reason() {
    let (_held, _m, coord, b1) = t78("t63-held-short");
    let [_, stub, ..] = crate::plan::template::stubs("T78");
    plan_files(
        &b1.join("specs/open/features/489-next"),
        format!("# p\n\n{stub}"),
    );
    let (r, manifest) = bundled(&coord, ROUND, &["--missing-ok", "the section is late"]);
    assert_eq!(r.code, 2, "{}", r.stdout);
    assert!(manifest.is_empty(), "{manifest}");
    for said in [
        "T78's plan section is the unfilled stub",
        "its builder writes it and asks its rounds there",
        &b1.display().to_string(),
    ] {
        assert!(r.stderr.contains(said), "{said}: {}", r.stderr);
    }
    assert!(!r.stderr.contains("MISSING_OK="), "{}", r.stderr);
}

// No builder's tree holds the task: the tree it ran in is read and said so, and a stub or too few rounds are refused, naming both.
#[test]
fn a_plan_round_whose_section_is_a_stub_or_whose_rounds_are_missing_is_refused() {
    let (_held, m, coord, b1) = t78("t63-short");
    hold(&m, &b1, &[]);
    // no round of T78's in the feature's one record
    karo_records::features::testkit::review(
        &coord.join("specs/open/features/489-next"),
        review(&[("### T70 another", "CLEAR")]),
    );
    let (r, manifest) = bundled(&coord, ROUND, &[]);
    assert_eq!(r.code, 2, "{}", r.stdout);
    assert!(manifest.is_empty(), "{manifest}");
    for said in [
        "T78's plan section is the unfilled stub",
        "0 of the 2 rounds before round 3",
        &coord.display().to_string(),
        "MISSING_OK=",
    ] {
        assert!(r.stderr.contains(said), "{said}: {}", r.stderr);
    }
    // written, with one round of the two
    let d = coord.join("specs/open/features/489-next");
    plan_files(&d, SECTION);
    karo_records::features::testkit::review(&d, review(&[("### T78 the runner's wake", "CLEAR")]));
    let (r, _) = bundled(&coord, ROUND, &[]);
    assert_eq!(r.code, 2, "{}", r.stdout);
    assert!(
        r.stderr.contains("1 of the 2 rounds before round 3") && !r.stderr.contains("stub"),
        "{}",
        r.stderr
    );
    // the reason it is gone given, the arbiter weighs the gap
    let (r, manifest) = bundled(&coord, ROUND, &["--missing-ok", "the tree was released"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    for said in [
        "## Missing from the record (bundled anyway: the tree was released)",
        "1 of the 2 rounds before round 3",
        &format!(
            "Tree read: {}, where it ran: no builder's tree holds the task",
            coord.display()
        ),
    ] {
        assert!(manifest.contains(said), "{said}: {manifest}");
    }
}

// Catches a repair's round bundled with its task's settled rounds, or its short record passed as whole on their count (S1029).
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
#[test]
fn a_repair_s_round_is_bundled_with_the_repair_s_own_rounds() {
    let (_held, m, coord, b1) = t78("s1029-repair");
    hold(&m, &b1, &[]);
    let d = coord.join("specs/open/features/489-next");
    let rep = "### T78 repair r640 (the batch's red)";
    plan_files(&d, format!("# p\n\n{rep}\n\nx\n"));
    let task = "### T78 the runner's wake";
    let settled = [(task, "BLOCKED"), (task, "CLEAR"), (rep, "BLOCKED")];
    karo_records::features::testkit::review(&d, review(&settled));
    let round = "round:spec-fidelity|plan:489-next#T78-r640@3";
    let (r, _) = bundled(&coord, round, &[]);
    let short = "1 of the 2 rounds before round 3 of T78-r640";
    assert!(r.code == 2 && r.stderr.contains(short), "{}", r.stderr);
    let whole = [&settled[..], &[(rep, "BLOCKED")]].concat();
    karo_records::features::testkit::review(&d, review(&whole));
    let (r, manifest) = bundled(&coord, round, &[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let shown = manifest.contains("### Round 2: BLOCKED") && !manifest.contains("### Round 3:");
    assert!(shown, "{manifest}");
    // a repair no round names has had none
    let (r, _) = bundled(&coord, &round.replace("r640", "r641"), &[]);
    assert!(r.stderr.contains("0 of the 2 rounds"), "{}", r.stderr);
}
