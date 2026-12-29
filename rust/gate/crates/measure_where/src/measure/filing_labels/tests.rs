use std::path::Path;

use karo_os::tempdir::TempDir;

use super::super::feature_report::tests::{git, put};
use super::*;

const WHEN: &str = "2026-12-26T10:00:00Z";

fn commit(root: &Path, subject: &str) -> String {
    git(root, WHEN, &["add", "-A"]);
    git(root, WHEN, &["commit", "-q", "-m", subject]);
    git(root, WHEN, &["rev-parse", "HEAD"])
}

fn task(root: &Path, id: &str, title: &str, types: &str) {
    let text = format!("---\nid: {id}\ntitle: {title}\n{types}---\n\n### {id}\n");
    put(root, &format!("specs/open/standalone-tasks/{id}.md"), &text);
}

// A last look, then four tasks to read, one moved, one malformed, and a label mended after its filing.
fn world(root: &Path) {
    karo_gate_core::ci::fixtures::held(root, &["-b", "main"]);
    task(root, "S1", "read by the last look", "type: Hook\n");
    let base = commit(root, "x");
    put(
        root,
        KEPT,
        &format!("{{\"command\":\"make filing-labels\",\"base\":\"{base}\"}}\n"),
    );
    task(root, "S2", "[bugfix] [perf] a slow hook", "type: Hook\n");
    task(root, "S3", "an old one (moved from 477 T1)", "type: Lane\n");
    put(root, "specs/open/standalone-tasks/S4.md", "no header\n");
    commit(root, "S2 filed from the coordinator's tree");
    task(root, "S5", "a landing", "type: Lane\n");
    commit(root, "S5 filed from a paperwork tree");
    task(root, "S6", "a guide", "");
    task(root, "S7", "a check", "type: Check, Speed-up\n");
    task(root, "S2", "a slow hook", "type: Hook, Speed-up\n");
    commit(root, "S9: what it left");
}

fn ask(root: &Path, more: &[&str]) -> Reply {
    let mut words = vec!["--root", root.to_str().unwrap()];
    words.extend(more);
    cli(&words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>())
}

// Would catch a label shown to the reader, a label read as it was mended later, a task sampled that nobody filed, a difference passed over
// unruled, and a look whose shares or base are not kept.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_look_shows_no_label_until_the_reader_has_typed_and_keeps_what_was_ruled() {
    let dir = TempDir::new("filing-labels");
    let root = dir.path();
    world(root);
    let said = ask(root, &[]).stdout;
    assert!(said.starts_with("4 tasks as they were filed."), "{said}");
    assert!(said.contains("\nS2: a slow hook\n"), "{said}");
    for absent in ["S1:", "S3:", "S4:", "type: ", "Speed-up"] {
        assert!(!said.contains(absent), "{absent}: {said}");
    }
    assert!(ask(root, &["--count", "1"]).stdout.starts_with("1 tasks"));

    let labels = root.join("labels");
    let given = labels.to_str().unwrap();
    std::fs::write(&labels, "S2: Hook, Speed-up\nS5: Lane\nS6: Nonsense\n").unwrap();
    let none = ask(root, &["--labels", given]);
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("for S6, S7:"), "{}", none.stderr);
    std::fs::write(
        &labels,
        "S2: speed-up, Hook\nS5: Lane\nS6: Rule text\nS7: Check\n",
    )
    .unwrap();
    let said = ask(root, &["--labels", given]).stdout;
    let both = "S2: filed `Hook`, read `Hook, Speed-up`\n  a slow hook";
    assert!(said.contains(both), "{said}");
    assert!(!said.contains("S5:"), "{said}");

    let ruling = root.join("ruling");
    let last = ["--labels", given, "--ruled", ruling.to_str().unwrap()];
    std::fs::write(
        &ruling,
        "S2: incomplete - it is slow\nS6: wrong\nS7: odd - why\n",
    )
    .unwrap();
    let none = ask(root, &last);
    assert!(none.stderr.contains("for S6, S7:"), "{}", none.stderr);
    std::fs::write(
        &ruling,
        "S2: incomplete - it is slow\nS6: wrong - none given\nS7: reader - it is\n",
    )
    .unwrap();
    let done = ask(root, &last);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    let kept = std::fs::read_to_string(root.join(KEPT)).unwrap();
    let line: Value = serde_json::from_str(kept.lines().last().unwrap()).unwrap();
    assert_eq!(kept.lines().count(), 2);
    assert_eq!(
        line["base"],
        git(root, WHEN, &["rev-parse", "HEAD"]).as_str()
    );
    assert_eq!(
        line["ruled"],
        json!({"incomplete": 1, "reader": 1, "right": 1, "wrong": 1})
    );
    assert_eq!(line["by_type"]["Hook"], json!({"incomplete": 1}));
    assert_eq!(line["by_filer"]["paperwork tree"], json!({"right": 1}));
    assert_eq!(
        line["by_filer"]["another commit"],
        json!({"reader": 1, "wrong": 1})
    );
    let rows = std::fs::read_to_string(root.join(line["rows"].as_str().unwrap())).unwrap();
    let row = "S2\tcoordinator\tHook\tHook, Speed-up\tincomplete\n";
    assert!(rows.contains(row), "{rows}");
}

// Would catch a look begun from nowhere, and a file that cannot be read taken for an empty one.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn what_cannot_be_read_is_said() {
    let dir = TempDir::new("filing-labels-none");
    let root = dir.path();
    karo_gate_core::ci::fixtures::held(root, &["-b", "main"]);
    let none = ask(root, &[]);
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("holds no look with a `base`"));
    assert_eq!(ask(root, &["--odd"]).code, 2);
    world(root);
    let none = ask(root, &["--labels", "/no/such/file"]);
    assert!(none.stderr.contains("/no/such/file: "), "{}", none.stderr);
}
