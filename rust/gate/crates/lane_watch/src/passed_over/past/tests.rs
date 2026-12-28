use super::{blobs, line_of, open_in, Asks, Past};

// Catches a finished or closed task read as open, or a feature's list and a task's own file read apart.
#[test]
fn both_layouts_give_the_open_tasks_alone() {
    let list = "# Tasks\n- [ ] T08 [blocking] a\n      research: sources\n- [x] T9 b\n- [ ] GM review\n- [ ] T10 c\n";
    let read = open_in("specs/502-x/tasks.md", list);
    let want = [
        ("502 T8", "[blocking] a\n      research: sources"),
        ("502 T10", "c"),
    ];
    assert_eq!(read, want.map(|(n, l)| (n.to_owned(), l.to_owned())));
    let file = "---\nid: F503.T65\ntitle: a title\ntype: Check\nblocking: yes\n---\n";
    let read = open_in("specs/open/features/503-x/tasks/F503.T65.md", file);
    assert_eq!(read[0].0, "503 T65");
    assert!(read[0].1.contains("[blocking]") && read[0].1.contains("a title"));
    for path in [
        "specs/closed/standalone-tasks/S1.md",
        "specs/502-x/archive/tasks.md",
        "docs/tasks.md",
        "specs/open/standalone-tasks/notes.md",
        "specs/x/tasks.md",
        "README.md",
    ] {
        assert!(open_in(path, list).is_empty(), "{path}");
    }
    let done = "---\nid: S1\ntitle: a\ntype: Check\nwithdrawn: built\n---\n";
    assert_eq!(line_of("S1", done), None);
    assert_eq!(line_of("S1", "no header"), None);
}

// Catches the answers read out of step after a name that git holds nothing by.
#[test]
fn each_name_gets_its_own_answer() {
    let out = b"aa blob 3\na\nb\nstaging:x missing\nbb blob 0\n\n";
    assert_eq!(
        blobs(out, 4),
        [Some("a\nb".to_owned()), None, Some(String::new()), None]
    );
}

struct Silent;

impl Asks for Silent {
    fn git(&self, _: &[&str]) -> Option<String> {
        Some("\n".to_owned())
    }
    fn batch(&self, _: String) -> Option<Vec<u8>> {
        None
    }
}

// Catches a stretch before the branch began read as an empty queue.
#[test]
fn a_stretch_that_staging_does_not_reach_is_not_read() {
    assert!(Past::read(&Silent, "a", "b").is_none());
    assert!(Silent.batch(String::new()).is_none());
}
