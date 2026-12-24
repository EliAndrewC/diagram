// The process reviewer's holds: a note's clause read, and the notes read from the clone or, at `staged`, from `staging`.

use super::*;
use l7r_base::tempdir::TempDir;

fn names(h: &[Held]) -> Vec<&str> {
    h.iter().map(|h| h.name.as_str()).collect()
}

// A line as the reviewer notes hold them: 477 T31 alone is held, though 477 T22 and T30 stand in the same line, and the count
// beside `lane-253:` is no feature.
#[test]
fn a_clause_saying_held_for_holds_the_tasks_named_before_it() {
    let line = "A first case (the GM, 2026-12-07): 477 T22 reached main by the direct route; 477 T30 makes the next batch hold the \
                lane on one repair (lane-253: 3 changes held 24.4 min, once in about 8 hours); 477 T31 (land a batch past a red main \
                already carries) is held for this; a full-lane coverage run took 373.6 s.";
    let h = held(line, "docs/process/reviewer-notes/part-14.md");
    assert_eq!(names(&h), ["477 T31"]);
    assert!(h[0]
        .reason
        .contains("process reviewer in docs/process/reviewer-notes/part-14.md"));
    // several tasks, a feature carried, a task named twice once
    let h = held(
        "468 T5, T6a and 470 T2 are held for it. 468 T5 is held for that too",
        "n.md",
    );
    assert_eq!(names(&h), ["468 T5", "468 T6a", "470 T2"]);
    // lifted in words; a task with no feature before it; a count of other digits
    assert!(held(
        "477 T31 is no longer held for this; 477 T32 is not held for it",
        "n.md"
    )
    .is_empty());
    assert!(held(
        "T31 is held for this; 12 T4 and 1234 T5 are held for it",
        "n.md"
    )
    .is_empty());
    assert!(held("477 T31 is held, nothing for", "n.md").is_empty());
}

// `git grep`'s own `<ref>:<path>:<text>` lines are what the reading takes apart, so the real git is asked.
mod e2e {
    use super::*;

    fn git(root: &Path, args: &[&str]) {
        let o = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }

    // The clone's own notes, in name order; at `staged`, `staging`'s alone; no notes, nothing.
    #[test]
    fn the_notes_are_read_where_the_queue_reads_its_tasks() {
        let tmp = TempDir::new("reviewer-holds");
        let clone = tmp.join("clone");
        std::fs::create_dir_all(&clone).unwrap();
        assert!(read(&clone).is_empty());
        git(&clone, &["init", "-q"]);
        let dir = clone.join(DIR);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("part-2.md"), "451 T2 is held for it\n").unwrap();
        std::fs::write(dir.join("part-1.md"), "451 T1 is held for it\n").unwrap();
        let h = read(&clone);
        assert_eq!(names(&h), ["451 T1", "451 T2"]);
        assert!(h[1].reason.contains(&format!("{DIR}/part-2.md")));
        git(&clone, &["add", "-A"]);
        git(&clone, &["commit", "-q", "-m", "notes"]);
        git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
        std::fs::write(
            dir.join("part-3.md"),
            "451 T3 is held for it, the clone's alone\n",
        )
        .unwrap();
        std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
        std::fs::write(
            clone.join("docs/settings/switches.json"),
            "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
        )
        .unwrap();
        let h = read(&clone);
        assert_eq!(names(&h), ["451 T1", "451 T2"]);
        assert!(h[0].reason.contains(&format!("{DIR}/part-1.md")));
    }
}
