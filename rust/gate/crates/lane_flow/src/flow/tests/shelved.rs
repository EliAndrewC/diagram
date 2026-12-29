// A FEATURE'S DIRECTORY FOLLOWS ITS STATE (498 FR-012): the hand-in of its last open box takes it to `specs/closed/features/` in the one
// commit that ticks it, and the ejection of that hand-in brings it back to `specs/open/features/` with its box open.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_carry::eject_revert::{eject, Ejection};

use super::{handed, World, DEVELOP, STAGING, WORK};

const OPEN: &str = "specs/open/features/900-flow";
const CLOSED: &str = "specs/closed/features/900-flow";

// Feature 900 on `staging`, T01 its one open box, and the builder's tree at that tip.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    l7r_gate_core::ci::fixtures::tick(&w.tree, OPEN, &["T02"]);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "T02 done"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    w
}

fn specs(root: &Path) -> String {
    git(root, &["ls-tree", "-r", "--name-only", STAGING, "specs/"])
}

#[test]
fn a_hand_in_that_closes_its_feature_moves_it_and_its_ejection_brings_it_back() {
    let w = world("flow-shelved");
    let was = w.tip(STAGING);
    let said = w.hand_in();
    handed(&said);
    let moved = "hand-in: 900-flow is closed, so moved to specs/closed/features/\n";
    assert!(said.stdout.contains(moved), "{}", said.stdout);
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let all = specs(&w.root);
    assert!(all.contains(&format!("{CLOSED}/report.md")), "{all}");
    assert!(!all.contains(OPEN), "{all}");
    assert!(w.changed(&tip).contains(&WORK.to_owned()));

    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: tip.clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: tip,
        batch: "check-498".to_owned(),
        why: "red".to_owned(),
        ..Ejection::default()
    };
    eject(&lane, "2026-12-24T11:11:46Z", &e).unwrap();
    let all = specs(&w.root);
    assert!(!all.contains(CLOSED), "{all}");
    assert!(
        all.contains(&l7r_gate_core::ci::fixtures::task_file(OPEN, "T01")),
        "{all}"
    );
}

// THE LAST BOX TICKED BY A HAND-IN WITH NO CODE, trees starting at `develop`: the feature is closed there at once, with no promotion; the same
// hand-in with a file of code leaves it open there, its reply naming the commit.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_hand_in_with_no_code_that_closes_its_feature_closes_it_on_develop_too() {
    for code in [false, true] {
        let w = world("flow-shelved-develop");
        git(&w.root, &["update-ref", DEVELOP, STAGING]);
        let by = l7r_lane::tiers::By {
            why: "the flow test starts trees at develop",
            who: "t",
            utc: "2026-12-25T00:00:00Z",
        };
        let clone = l7r_lane_facts::knobs::clone_of(&w.common);
        put(&w.tree, &format!("{OPEN}/answers.md"), "# Answers\n");
        let said = if code {
            w.hand_in()
        } else {
            let msg = "900 T01: the answers\n\nDecisions: none";
            let var = |name: &str| (if name == "MSG" { msg } else { "" }).to_owned();
            l7r_gate_land::hand_in_with(&["T01".to_owned(), "900".to_owned()], &w.tree, &var)
        };
        handed(&said);
        let there = git(
            &w.root,
            &["ls-tree", "-r", "--name-only", DEVELOP, "specs/"],
        );
        assert_eq!(
            there.contains(&format!("{CLOSED}/answers.md")),
            !code,
            "{there}"
        );
        assert_eq!(there.contains(OPEN), code, "{there}");
        let want = if code {
            format!("(900 T01: the flow's work) changed it together with {WORK}")
        } else {
            "hand-in: files under specs/ alone, so put onto develop at once".to_owned()
        };
        assert!(said.stdout.contains(&want), "{}", said.stdout);
    }
}

// The commands a filing starts that closes feature 900 with `parts` parts in its archive, which move with it.
fn starts_to_close(tag: &str, parts: usize) -> usize {
    let w = world(tag);
    let c = &w.coordinator;
    git(c, &["checkout", "-q", "--detach", STAGING]);
    let names: Vec<String> = (0..parts).map(|n| format!("plan-done/{n:02}.md")).collect();
    for (n, name) in names.iter().enumerate() {
        put(
            c,
            &format!("{OPEN}/archive/{name}"),
            &format!("### T{} a\n\ndone\n", n + 100),
        );
    }
    let index = serde_json::json!({"parts": {"plan-done.md": names}, "tasks": {}});
    put(c, &format!("{OPEN}/archive/index.json"), &index.to_string());
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "the archive"]);
    git(
        &w.root,
        &["update-ref", STAGING, &git(c, &["rev-parse", "HEAD"])],
    );
    l7r_gate_core::ci::fixtures::tick(c, OPEN, &["T01"]);
    put(c, &format!("{OPEN}/report.md"), "# Report\n");
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "900 closed"]);
    let started = Rc::new(Cell::new(0));
    let count = Rc::clone(&started);
    let before = l7r_os::spawn::answering(Some(Rc::new(move |_, _| {
        count.set(count.get() + 1);
        None
    })));
    let said = l7r_gate_land_filing::file_staged::file_committed(c, None);
    l7r_os::spawn::answering(before);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let all = specs(&w.root);
    let moved = all
        .lines()
        .filter(|p| p.starts_with(CLOSED) && p.contains("/plan-done/"));
    assert_eq!(moved.count(), parts, "{}\n{all}", said.stdout);
    started.get()
}

// A CLOSED FEATURE'S FILING STARTS NO PROCESS FOR EACH FILE IT MOVES: four closed features of some 1,200 files took minutes, and were taken
// for hung and stopped.
#[test]
fn a_filing_that_moves_many_files_starts_no_more_than_one_that_moves_few() {
    let few = starts_to_close("flow-shelved-few", 3);
    let many = starts_to_close("flow-shelved-many", 40);
    assert_eq!(few, many);
}

// What a feature leaves to look up never keeps it open: the hand-in of its last build task files, in its one commit, the task that holds
// the decision its work draws UNRESEARCHED, makes its open lookup a standalone task, and closes it.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts RESEARCH_WAITS_ON_SWITCH.follow_up_filed.
#[test]
fn a_hand_in_closes_its_feature_and_leaves_its_research_to_standalone_tasks() {
    let w = world("flow-follow-ups");
    let lookup = "---\nid: F900.T03\ntitle: how long a hut ran\ntype: Research\nresearch: physical\n---\n\nWhy.\n";
    put(&w.tree, &format!("{OPEN}/tasks/F900.T03.md"), lookup);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "T03 filed"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    let page = "research/questions/0003-tree.drawing.html";
    let item = "<ul><li>A gate, UNRESEARCHED.<span class=\"item\" data-item=\"gate\" data-label=\"UNRESEARCHED\"></span></li></ul>\n";
    put(&w.tree, page, item);
    let said = w.hand_in();
    handed(&said);
    assert!(
        said.stdout.contains("hand-in: 900-flow is closed"),
        "{}",
        said.stdout
    );
    let all = specs(&w.root);
    assert!(!all.contains(OPEN), "{all}");
    let of = |id: &str| {
        let at = format!("{STAGING}:specs/open/standalone-tasks/{id}.md");
        git(&w.root, &["show", &at])
    };
    let held = format!("- Holds: `{page}#gate` - A gate, UNRESEARCHED.");
    assert!(of("S1").contains(&held), "{}", of("S1"));
    assert!(of("S2").contains("moved-from: F900.T03"), "{}", of("S2"));
}

// A decision that a building document's part draws UNRESEARCHED is held by a task too. The documents moved out of `docs/guidance/` and the
// hand-in went on looking there, and a part's claims are the whole document's, named by its head (503 T74).
// Asserts RESEARCH_WAITS_ON_SWITCH.follow_up_filed.
#[test]
fn a_hand_in_files_the_research_a_building_document_s_part_leaves() {
    let w = world("flow-building-doc");
    let head = "# Drawing\n\n## Parts\n\n- [part-1](drawing/part-1.md)\n";
    put(&w.tree, "map-data/buildings/drawing.md", head);
    let part = "# Drawing, part 1\n\nPart 1 of drawing.md.\n\n## Wells\n\n<!-- Research: the curb - UNRESEARCHED: 3 ft across -->\nA curb.\n";
    put(&w.tree, "map-data/buildings/drawing/part-1.md", part);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "the documents"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    let more = part.replace("3 ft", "4 ft");
    put(&w.tree, "map-data/buildings/drawing/part-1.md", &more);
    let said = w.hand_in();
    handed(&said);
    let filed = "S1 filed: it holds 1 UNRESEARCHED decision(s) of map-data/buildings/drawing.md";
    assert!(said.stdout.contains(filed), "{}", said.stdout);
}

// A hand-in that closes a research feature whose claim is written and never checked: the claims round is left to a task that no builder is
// offered, since a builder is refused the round. S1626 was handed to one, who could do none of it (S1685).
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn a_hand_in_leaves_an_owed_claims_round_to_the_session() {
    let w = world("flow-claims-follow-up");
    let spec = format!("{OPEN}/spec.md");
    let text = std::fs::read_to_string(w.tree.join(&spec)).unwrap();
    let tagged = text.replace("**Affects**: tooling", "**Affects**: research record");
    put(&w.tree, &spec, &tagged);
    let page = "research/questions/0003-tree.html";
    put(&w.tree, page, "<h1>Tree</h1>\n<p>A reach is 12 ft.</p>\n");
    let code =
        format!("// Research: reach - {page}: 12 ft\npub fn reach() -> f64 {{\n    12.0\n}}\n");
    put(&w.tree, "rust/phases/src/lib.rs", &code);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "900: the reach"]);
    // the project lists its implementation check, answering what the real one finds missing here
    let owed = l7r_gate_claims::claims::impl_check::missing_each(&[&w.tree.join(OPEN)]).unwrap();
    assert!(!owed[0].is_empty());
    let owed = serde_json::json!(owed);
    l7r_gate_task_base::testkit::listed(&w.tree, "close-owed", &format!("echo '{owed}'"));
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "900: the project's list"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    let said = w.hand_in();
    handed(&said);
    let filed = "S1 filed for the session, held from the builders: it holds the claims round on 1 question(s) that 900-flow closes without";
    assert!(said.stdout.contains(filed), "{}", said.stdout);
    let task = format!("{STAGING}:specs/open/standalone-tasks/S1.md");
    let task = git(&w.root, &["show", &task]);
    assert!(task.contains("- Holds: `F900 question 0003` - "), "{task}");
    let holds = l7r_lane::pool_hold::read(&w.common);
    let hold = l7r_lane::pool_hold::holding(&holds, "standalone S1").unwrap();
    assert_eq!(hold.on, ["session"]);
}

// The feature's `tasks.md` in the builder's tree with `more` after its boxes, and `files` beside it, on `staging`.
fn world_with(tag: &str, more: &str, files: &[(&str, &str)]) -> World {
    let w = world(tag);
    let tasks = std::fs::read_to_string(w.tree.join(OPEN).join("tasks.md")).unwrap();
    put(
        &w.tree,
        &format!("{OPEN}/tasks.md"),
        &format!("{}\n{more}", tasks.trim_end()),
    );
    for (path, text) in files {
        put(&w.tree, path, text);
    }
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "his box"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    w
}

const GM: &str = "- [ ] GM review (make gm-reviewed F=900) [lands-open]\n";

// The last hand-in of a feature closes it, no row of its review waiting on the GM: its report written, its folder moved and the coverage
// ledger's paths with it, in the one commit.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn a_last_hand_in_closes_a_feature_and_moves_the_ledger_s_paths() {
    let row = |home: &str| format!("{{\"id\": \"RN-1\", \"source\": \"{home}/request.md\"}}\n");
    let ledger = "docs/process/coverage.jsonl";
    let reviewed = "{\"finding\": \"f\", \"reviewed\": \"2026-12-20\"}\n";
    let rows = format!("{OPEN}/gm-review.jsonl");
    let files = [(ledger, row(OPEN)), (rows.as_str(), reviewed.to_owned())];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let w = world_with("flow-last-hand-in", "", &files);
    let said = w.hand_in();
    handed(&said);
    let all = specs(&w.root);
    assert!(all.contains(&format!("{CLOSED}/report.md")), "{all}");
    assert!(!all.contains(OPEN), "{all}");
    let of = |path: &str| git(&w.root, &["show", &format!("{STAGING}:{path}")]);
    assert_eq!(of(ledger).trim(), row(CLOSED).trim());
    let owed = crate::log::read(&w.common);
    assert!(!owed.iter().any(|l| l["unclosed"].is_string()), "{owed:?}");
}

// The same hand-in where the feature owes a measurement another carried to it: the work is handed in, the feature stays open, and the lane's
// owed line says so to the session at once.
// Asserts FEATURE_CLOSES_WITH_REPORT.unclosed_said.
#[test]
fn a_last_hand_in_that_cannot_close_its_feature_says_so_to_the_session() {
    let carries = "# Y\n\n`Carried: SC-001 -> 900 speed`\n";
    let other = [("specs/open/features/901-y/spec.md", carries)];
    let w = world_with("flow-unclosed", GM, &other);
    let said = w.hand_in();
    handed(&said);
    let all = specs(&w.root);
    assert!(
        all.contains(&format!("{OPEN}/report.md")),
        "{all}\n{}",
        said.stdout
    );
    let lines = crate::log::read(&w.common);
    let owed = lines.iter().find(|l| l["unclosed"] == "900-flow").unwrap();
    let line = owed["line"].as_str().unwrap();
    assert!(
        line.contains(
            "900-flow has no open task left and is not closed: 901-y's SC-001 is carried here"
        ),
        "{line}"
    );
}
