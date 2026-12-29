// The claims' verbs, each asked as a landing or a hand-in asks it.

use karo_gate_core::ci::fixtures::{git, held_repo, put};
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use crate::tests::ask;

const LIB: &str = "rust/phases/src/lib.rs";
const CODE: &str =
    "// Research: reach - GUESS: 12 ft, the flow's own\npub fn reach() -> f64 {\n    12.0\n}\n";
const FEATURE: &str = "specs/open/features/449-x";

// A repository whose one claim is new.
fn repo(tag: &str) -> TempDir {
    let root = held_repo(tag);
    put(&root, LIB, CODE);
    put(&root, "research/questions/0001-a.html", "<h1>A</h1>\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    root
}

// Would catch a claim a hand-in owes passed over, or one of a file it did not change said to be its own.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn the_claims_that_the_changed_files_owe_are_listed() {
    let root = repo("landing-claims-owed");
    let owed = |files: &str| {
        let said = ask(&root, &["landing", "claims-owed"], files.as_bytes());
        assert_eq!(said.code, 0, "{}", said.stderr);
        serde_json::from_str::<Value>(&said.stdout).unwrap()
    };
    let key = "rust/phases/src/lib.rs::reach#reach";
    assert_eq!(owed(LIB), json!([{"key": key, "why": "new", "by": [LIB]}]));
    assert_eq!(owed("docs/a.md\n"), json!([]));
}

// Would catch a rekey that fails read as gone through, and one asked for work that can move no row: the index here is no JSON, so a rekey
// that runs fails.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_rekey_is_run_only_for_work_that_can_move_a_row() {
    let root = repo("landing-claims-rekey");
    put(&root, "docs/generated/claims-index.json", "no object\n");
    let rekey = |files: &str| {
        let words = ["landing", "claims-rekey", "HEAD"];
        ask(&root, &words, files.as_bytes())
    };
    assert_eq!(rekey("docs/a.md\n").code, 0);
    let failed = rekey(LIB);
    assert_eq!(failed.code, 1);
    assert!(
        failed.stderr.contains("JSONDecodeError"),
        "{}",
        failed.stderr
    );
}

// Would catch a landing told that nothing is open where the report could not be made, and an open finding of its own code left out.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn the_open_findings_are_the_report_s_and_a_report_that_fails_is_an_error() {
    let root = repo("landing-claims-open");
    let input = json!({"base": "", "changed": [LIB]}).to_string();
    let open = || ask(&root, &["landing", "open-claims"], input.as_bytes());
    let said = open();
    assert_eq!((said.code, said.stdout.as_str()), (0, ""));
    put(&root, "docs/generated/claims-index.json", "no object\n");
    let failed = open();
    assert_eq!(failed.code, 1);
    assert!(
        failed.stderr.contains("JSONDecodeError"),
        "{}",
        failed.stderr
    );
    let unread = ask(&root, &["landing", "open-claims"], b"[]");
    let why = "its input is not what it reads: ";
    assert!(unread.code == 1 && unread.stderr.starts_with(why));
}

// Would catch a carried finding whose row or task is not written, or one said to be filed though it was not.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_carry_is_filed_as_a_task_with_its_row() {
    let root = repo("landing-claims-carry");
    karo_gate_core::ci::fixtures::tasks(&root, FEATURE, &["T1 a"]);
    let carry = |dir: String| {
        let input = json!({"dir": dir, "keys": ["k"], "ruling": "why"}).to_string();
        ask(&root, &["landing", "claims-carry"], input.as_bytes())
    };
    let said = carry(root.join(FEATURE).display().to_string());
    assert!(
        said.stdout.contains("1 finding(s) filed into 449-x T"),
        "{}",
        said.stderr
    );
    let row = std::fs::read_to_string(root.join(FEATURE).join("claims-carried.jsonl")).unwrap();
    let row: Value = serde_json::from_str(&row).unwrap();
    assert_eq!(
        (&row["keys"], &row["ruling"]),
        (&json!(["k"]), &json!("why"))
    );
    // where a file stands in the directory's place nothing can be written
    assert_eq!(carry(root.join(LIB).display().to_string()).code, 1);
}

// Would catch a decision left to look up with no task, and a second task for the same one.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_decision_drawn_with_no_research_has_a_task_filed() {
    let root = repo("landing-claims-follow-ups");
    let drawn = CODE.replace("GUESS", "UNRESEARCHED");
    put(&root, LIB, &drawn);
    let file = || {
        let input = json!({"from": "900 T01", "files": [LIB]}).to_string();
        let said = ask(&root, &["landing", "follow-ups"], input.as_bytes());
        assert_eq!(said.code, 0, "{}", said.stderr);
        said.stdout
    };
    let filed = "S1 filed: it holds 1 UNRESEARCHED decision(s) of rust/phases/src/lib.rs";
    let said = file();
    assert!(said.starts_with(filed), "{said}");
    assert!(root.join("specs/open/standalone-tasks/S1.md").is_file());
    assert_eq!(file(), "");
}

// The same for a building document's part, whose claims are the whole document's, named by its head (503 T74).
// Asserts RESEARCH_WAITS_ON_SWITCH.follow_up_filed.
#[test]
fn a_building_document_s_part_has_its_task_filed_under_its_head() {
    let root = repo("landing-claims-part");
    let head = "# Drawing\n\n## Parts\n\n- [part-1](drawing/part-1.md)\n";
    put(&root, "map-data/buildings/drawing.md", head);
    let part = "map-data/buildings/drawing/part-1.md";
    put(&root, part, "# Drawing, part 1\n\nPart 1 of drawing.md.\n\n## Wells\n\n<!-- Research: the curb - UNRESEARCHED: 3 ft across -->\nA curb.\n");
    let input = json!({"from": "", "files": [part]}).to_string();
    let said = ask(&root, &["landing", "follow-ups"], input.as_bytes());
    let filed = "S1 filed: it holds 1 UNRESEARCHED decision(s) of map-data/buildings/drawing.md";
    let held = said.stdout.contains(filed);
    assert!(held, "{}{}", said.stdout, said.stderr);
}

// A claims round marked in one tree is in flight for a landing asked from another tree of the same clone, since every linked worktree
// shares the common git directory. Would catch a mark kept in a worktree's private one. A separate clone sees none.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_round_marked_in_a_builder_s_tree_is_in_flight_from_the_lane_s_tree() {
    let root = repo("landing-claims-flight");
    let builder = root.join("pool-tree");
    let lane = root.join("lane-tree");
    for tree in [&builder, &lane] {
        let at = tree.to_string_lossy();
        git(&root, &["worktree", "add", "-q", "--detach", &at]);
    }
    let words = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
    let marks = std::path::PathBuf::from(git(&builder, &words)).join("claims-in-flight");
    std::fs::create_dir_all(&marks).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let mark = json!({"bundle": "/tmp/l7r-claims/t05", "at": now.unwrap().as_secs_f64()});
    std::fs::write(marks.join("0123456789abcdef.json"), mark.to_string()).unwrap();
    let seen = |at: &std::path::Path| ask(at, &["landing", "claims-in-flight"], b"").stdout;
    assert_eq!(seen(&lane), "/tmp/l7r-claims/t05");
    assert_eq!(seen(&root), "/tmp/l7r-claims/t05");
    assert_eq!(seen(&repo("landing-claims-flight-other")), "");
    // the claims such a check judges, by the keys its bundle names
    let bundle = root.join("t06");
    put(&root, "t06/units.json", "{\"a::x#1\": {}, \"b::y#2\": {}}");
    let mark = json!({"bundle": bundle, "at": mark["at"]});
    std::fs::write(marks.join("1123456789abcdef.json"), mark.to_string()).unwrap();
    let judged = ask(&lane, &["landing", "claims-judged"], b"").stdout;
    assert_eq!(judged, "a::x#1\nb::y#2");
}
