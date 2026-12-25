// The marks of the open tasks, read from a list, from files and from a commit.

use super::*;
use l7r_base::tempdir::TempDir;
use std::path::Path;

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(root: &Path, words: &[&str]) {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut cmd = std::process::Command::new("git");
    let done = cmd.arg("-C").arg(root).args(who).args(words).output();
    assert!(done.unwrap().status.success(), "{words:?}");
}

fn task(id: &str, fields: &str) -> String {
    format!("---\nid: {id}\ntitle: the work\n{fields}---\n\nwords\n")
}

fn work(name: &str, kind: &str, types: &[&str], research: &[&str]) -> OpenWork {
    let owned = |w: &[&str]| w.iter().map(|w| (*w).to_owned()).collect();
    OpenWork {
        name: name.to_owned(),
        kind: kind.to_owned(),
        types: owned(types),
        research: owned(research),
    }
}

// Catches a task whose marks are lost by the form it is filed in, a finished or a malformed one read as open work, and a commit read
// otherwise than the tree it was made from.
// Asserts RESEARCH_WAITS_ON_SWITCH.tasks_passed_over.
#[test]
fn every_open_task_is_read_with_its_marks_in_a_tree_and_at_a_commit() {
    let d = TempDir::new("open-work");
    let feature = "specs/open/features/417-ways";
    put(
        &d,
        &format!("{feature}/tasks.md"),
        "- [ ] T01 [kind: docs/map] prices\n      research: physical, sources\n- [x] T02 done\n      research: sources\n- [ ] T03 bare\n",
    );
    put(
        &d,
        &format!("{feature}/tasks/01-T04-to-T04.md"),
        "- [ ] T04 [kind: no/such] of a part\n",
    );
    put(&d, &format!("{feature}/tasks/notes.md"), "- [ ] T09 x\n");
    put(
        &d,
        &format!("{feature}/tasks/F417.T05.md"),
        &task("F417.T05", "type: Lane, Map\nresearch: rendering\n"),
    );
    put(
        &d,
        &format!("{feature}/tasks/closed/F417.T06.md"),
        &task("F417.T06", "type: Map\n"),
    );
    let home = "specs/open/standalone-tasks";
    put(
        &d,
        &format!("{home}/S1.md"),
        &task("S1", "type: Research\nkind: local/tooling\n"),
    );
    put(
        &d,
        &format!("{home}/S2.md"),
        "---\nid: S2\ntitle: (moved) [kind: local/map] a wall\ntype: Map\n---\n",
    );
    put(
        &d,
        &format!("{home}/S3.md"),
        &task("S3", "type: Map\nwithdrawn: 2026-12-25: no defect\n"),
    );
    put(&d, &format!("{home}/S4.md"), "no header\n");
    put(&d, &format!("{home}/queue.txt"), "S1 fix\n");
    let expected = [
        work("417 T01", "docs/map", &[], &["physical", "sources"]),
        work("417 T03", "", &[], &[]),
        work("417 T04", "", &[], &[]),
        work("417 T05", "", &["Lane", "Map"], &["rendering"]),
        work("standalone S1", "local/tooling", &["Research"], &[]),
        work("standalone S2", "local/map", &["Map"], &[]),
    ];
    let read = |at| {
        let mut found = open_work(at).unwrap();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        found
    };
    assert_eq!(read(At::Tree(&d)), expected);
    git(&d, &["init", "-q"]);
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-qm", "x"]);
    assert_eq!(read(At::Rev(&d, "HEAD")), expected);
    assert!(open_work(At::Rev(&d, "no-such")).is_err());
}
