// RED FIRST, 477 T604: `make queue-add WAITS=` on an entry already open amends that line's waits in place, adding to what it waits
// on, never a second line; with no WAITS= it is refused as before, the refusal naming the amendment. WHY: 485 T136-T140 stood READY
// for an hour on 2026-12-16 though the session had asked them to wait on T130-T135 - `make queue-add` refused a task already queued,
// and only a guard-escaped plain edit of queue.txt set their waits.

use super::ask;
use crate::builder_tree::tests::layout_world;

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn waits_on_an_entry_already_queued_amend_its_line_in_place() {
    let (_dir, root) = layout_world("queue-add-amend");
    let at = root.join("specs/9001-x/queue.txt");
    let first = ask(
        "queue-add",
        &["T01", "9001", "fix", "", "", "", "docs/g.md"],
        &root,
    );
    assert_eq!(first.code, 0, "{}", first.stderr);
    let lines = std::fs::read_to_string(&at).unwrap().lines().count();
    let waits = |w: &str| {
        ask(
            "queue-add",
            &["T01", "9001", "fix", "", "", "", "", w],
            &root,
        )
    };
    let amended = waits("T02 T03");
    assert_eq!(amended.code, 0, "{}", amended.stderr);
    assert_eq!(
        amended.stdout,
        "queue-add: specs/9001-x/queue.txt line 6 amended: T01 fix crates=- files=docs/g.md waits=T02,T03\n"
    );
    let text = std::fs::read_to_string(&at).unwrap();
    assert_eq!(text.lines().count(), lines, "{text}");
    assert!(
        text.ends_with("\nT01 fix crates=- files=docs/g.md waits=T02,T03\n"),
        "{text}"
    );
    // a second amendment adds to the waits, a wait already there named once
    let again = waits("T03,alone");
    assert_eq!(again.code, 0, "{}", again.stderr);
    let text = std::fs::read_to_string(&at).unwrap();
    assert!(
        text.ends_with("\nT01 fix crates=- files=docs/g.md waits=T02,T03,alone\n"),
        "{text}"
    );
    // a wait on a task with no box is still refused, the line left as it is
    let unboxed = waits("T99");
    assert_eq!(unboxed.code, 2);
    assert!(
        unboxed.stderr.contains("waits=T99: T99 has no box"),
        "{}",
        unboxed.stderr
    );
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);
    // a bundle overlapping the entry is no amendment of it: refused as before
    let bundle = ask(
        "queue-add",
        &["T01,T02", "9001", "fix", "", "", "", "", "T03"],
        &root,
    );
    assert_eq!(bundle.code, 2, "{}", bundle.stdout);
    assert!(
        bundle
            .stderr
            .contains("T01,T02 fix overlaps T01 fix, already queued"),
        "{}",
        bundle.stderr
    );
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);
}

// RED FIRST, 490 T60: `FILES="-<path> +<path>"` on an entry already open drops and adds paths of its `files=` in place. WHY: 490
// T02's opening check had a file split out of its conversion's `files=`, and only a guard-escaped edit of queue.txt could.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn signed_files_on_an_entry_already_queued_amend_its_files_in_place() {
    let (_dir, root) = layout_world("queue-add-files");
    let at = root.join("specs/9001-x/queue.txt");
    let add = |tasks: &str, files: &str, waits: &str| {
        ask(
            "queue-add",
            &[tasks, "9001", "fix", "", "", "rust/a", files, waits],
            &root,
        )
    };
    let text = || std::fs::read_to_string(&at).unwrap();
    assert_eq!(add("T01", "docs/g.md docs/h.md", "T02").code, 0);
    assert_eq!(add("T03", "docs/k.md", "").code, 0);
    let lines = text().lines().count();
    // one path dropped, one added, one already there named once; the line's other fields and the other entries kept
    let amended = add("T01", "-docs/g.md +docs/i/ +docs/h.md", "");
    assert_eq!(amended.code, 0, "{}", amended.stderr);
    assert_eq!(
        amended.stdout,
        "queue-add: specs/9001-x/queue.txt line 6 amended: T01 fix crates=rust/a files=docs/h.md,docs/i waits=T02\n"
    );
    assert!(text().ends_with("\nT01 fix crates=rust/a files=docs/h.md,docs/i waits=T02\nT03 fix crates=rust/a files=docs/k.md\n"), "{}", text());
    assert_eq!(text().lines().count(), lines);
    // files and waits in one command; the last path dropped leaves `files=-`
    let both = add("T01", "-docs/h.md,-docs/i", "T03");
    assert_eq!(both.code, 0, "{}", both.stderr);
    assert!(
        text().contains("\nT01 fix crates=rust/a files=- waits=T02,T03\n"),
        "{}",
        text()
    );
    // a note and a GM wait on the line stand through the amendment, each its own field
    let noted = text().replace(
        "T03 fix crates=rust/a files=docs/k.md",
        "T03 fix crates=rust/a files=docs/k.md waits=T02,GM,alone note=held, as asked",
    );
    std::fs::write(&at, noted).unwrap();
    let kept = add("T03", "+docs/l.md", "");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(text().ends_with("\nT03 fix crates=rust/a files=docs/k.md,docs/l.md waits=T02,GM,alone note=held, as asked\n"), "{}", text());
}

// 490 T60: what a signed or unsigned `FILES=` cannot amend is refused, the queue left as it is.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn files_that_amend_no_open_entry_are_refused_and_nothing_is_written() {
    let (_dir, root) = layout_world("queue-add-files-refused");
    let at = root.join("specs/9001-x/queue.txt");
    let add = |files: &str, waits: &str| {
        ask(
            "queue-add",
            &["T03", "9001", "fix", "", "", "", files, waits],
            &root,
        )
    };
    // with no entry open a signed path has nothing to amend: refused, no queue written
    let none = add("-docs/g.md", "");
    assert_eq!(none.code, 2, "{}", none.stdout);
    assert!(none.stderr.starts_with("queue-add: refused - FILES=-docs/g.md amends an open entry, and specs/9001-x/queue.txt has none of T03 fix (make queue lists them): name a new entry's paths unsigned\n"), "{}", none.stderr);
    assert!(!at.exists());
    assert_eq!(add("docs/k.md", "").code, 0);
    let kept = std::fs::read_to_string(&at).unwrap();
    let queued = "refused - T03 fix is already queued, READY, at specs/9001-x/queue.txt line 6: T03 fix crates=- files=docs/k.md; on its own tasks and kind WAITS= adds to its waits and FILES=\"+<path> -<path>\" adds and drops paths, or add another once it is built\n";
    for (files, waits, why) in [
        // a path the entry does not hold is no drop; signed and unsigned paths are no one amendment
        ("-docs/z.md +docs/y.md", "", "refused - FILES=-docs/z.md: line 6 of specs/9001-x/queue.txt has no such path in files=docs/k.md\n"),
        ("docs/y.md -docs/k.md", "", "refused - FILES= mixes signed and unsigned paths: on an open entry sign each, +<path> to add, -<path> to drop\n"),
        // unsigned paths on an open entry are refused as a second line, never passed over for the waits beside them
        ("docs/y.md", "", queued),
        // a sign with no path names nothing to add
        ("+", "", queued),
        ("docs/y.md", "T02", queued),
    ] {
        let r = add(files, waits);
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(r.stderr.contains(why), "{}", r.stderr);
        assert_eq!(std::fs::read_to_string(&at).unwrap(), kept);
    }
}
