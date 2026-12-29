// The lines that given tasks changed, over a scratch clone.

use super::super::changed::{changed, Key};
use super::World;

fn key(feature: &str, ids: &[&str]) -> Key {
    let ids = ids.iter().map(|id| (*id).to_owned());
    (feature.to_owned(), ids.collect())
}

// Catches tests left out, a task closed under a subject that does not name it lost, a task of documents taken for unknown, and one that was
// only filed, or has no commit at all, taken for one that changed nothing.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_s_commits_are_told_with_their_lines_and_none_is_no_zero() {
    let w = World::new("pace-changed");
    let tasks = "specs/open/features/532-own/tasks";
    for id in ["S1", "S2", "S3"] {
        w.file(
            &format!("specs/open/standalone-tasks/{id}.md"),
            "its section\n",
        );
    }
    w.file(&format!("{tasks}/F532.T22.md"), "its section\n");
    w.commit("S3 filed from the coordinator's tree");
    w.file("src/a.rs", "let x = 1;\nlet y = 2;\n");
    w.file("src/tests.rs", "// a test\n");
    let code = w.commit("S1: the code");
    std::fs::remove_file(w.place.tree.join("specs/open/standalone-tasks/S2.md")).unwrap();
    w.file("docs/a.md", "words\n");
    let documents = w.commit("S2: the documents");
    std::fs::remove_file(w.place.tree.join(format!("{tasks}/F532.T22.md"))).unwrap();
    w.file("src/b.rs", "let z = 3;\n");
    let closed = w.commit("a subject that names no task");
    let asked = [
        key("standalone", &["S1"]),
        key("standalone", &["S2"]),
        key("532", &["T22"]),
        key("standalone", &["S3"]),
        key("main", &["r7"]),
    ];
    let of = changed(&w.place.common, "2026-01-01T00:00:00Z", &asked).unwrap();
    let want = [
        Some(vec![(code, 3)]),
        Some(vec![(documents, 0)]),
        Some(vec![(closed, 1)]),
        None,
        None,
    ];
    assert_eq!(of, want);
}
