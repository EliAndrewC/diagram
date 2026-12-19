// The edit lines read, the touched files found, and a delta with nothing to judge (451 T254: the reader moved here from
// `land/ready.rs`, its edges pinned by this crate's own tests).

use std::collections::BTreeSet;
use std::path::Path;

use super::{delta_of, edit_lines, touched, Delta};

fn git(at: &Path, args: &[&str]) {
    let ok = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(at)
            .args(["-c", "user.email=t@t", "-c", "user.name=t"])
            .args(args),
    )
    .map(|o| o.status)
    .unwrap()
    .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn only_a_task_tagged_write_with_a_time_is_an_edit_line() {
    let dir = l7r_base::tempdir::TempDir::new("touch-lines");
    let lines = [
        r#"{"ev":"PreToolUse","cat":"edit","task":"T1","t":"2026-11-25T10:00:00Z","path":"/t/a"}"#,
        r#"{"ev":"PostToolUse","cat":"read","task":"T1","t":"2026-11-25T10:00:00Z","path":"/t/a"}"#,
        r#"{"ev":"PostToolUse","cat":"edit" not json"#,
        r#"{"ev":"PostToolUse","cat":"edit","task":"T1","t":"no time","path":"/t/a"}"#,
        r#"{"ev":"PostToolUse","cat":"edit","task":"","t":"2026-11-25T10:00:00Z","path":"/t/a"}"#,
        r#"{"ev":"PostToolUse","cat":"edit","task":"T1","fallback":true,"t":"2026-11-25T10:00:00Z","path":"/t/a"}"#,
        r#"{"ev":"PostToolUse","cat":"bash","task":"T2","t":"2026-11-25T10:00:01Z","writes":["/t/b",3]}"#,
        r#"{"ev":"PostToolUse","cat":"edit","task":"T3","t":"2026-11-25T10:00:02Z","path":"/t/c"}"#,
    ];
    std::fs::write(dir.join("9-x.jsonl"), lines.join("\n")).unwrap();
    std::fs::write(dir.join("10-y.jsonl"), lines[7]).unwrap();
    let read: Vec<(String, String)> = edit_lines(&dir, "9-x")
        .into_iter()
        .map(|(task, _, path)| (task, path))
        .collect();
    assert_eq!(
        read,
        [
            ("T2".to_owned(), "/t/b".to_owned()),
            ("T3".to_owned(), "/t/c".to_owned())
        ]
    );
}

#[test]
fn a_file_is_touched_only_by_a_wanted_tasks_edit_under_a_known_tree() {
    let dir = l7r_base::tempdir::TempDir::new("touch-found");
    let lines = [
        r#"{"ev":"PostToolUse","cat":"edit","task":"T1","t":"2026-11-25T10:00:00Z","path":"/elsewhere/a.rs"}"#,
        r#"{"ev":"PostToolUse","cat":"edit","task":"T2","t":"2026-11-25T10:00:00Z","path":"/t/a.rs"}"#,
        r#"{"ev":"PostToolUse","cat":"edit","task":"T1","t":"2026-11-25T10:00:00Z","path":"/t/a.rs"}"#,
    ];
    std::fs::write(dir.join("9-x.jsonl"), lines.join("\n")).unwrap();
    let prefixes = ["/t/".to_owned()];
    let wanted = |t: &str| t == "T1";
    assert!(touched(&dir, "9-x", &prefixes, &Delta::default(), &wanted).is_empty());
    let mut delta = Delta::default();
    delta.judged.insert("a.rs".to_owned());
    // landed a day before the edit, committed by the push after it
    delta.landed.insert("a.rs".to_owned(), 1_795_514_400);
    delta.committed.insert("a.rs".to_owned(), 1_795_687_200);
    let found = touched(&dir, "9-x", &prefixes, &delta, &wanted);
    assert_eq!(found["a.rs"].0, "T1");
}

#[test]
fn a_delta_of_only_sectioned_files_judges_nothing() {
    let dir = l7r_base::tempdir::TempDir::new("touch-delta");
    git(&dir, &["init", "-q"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::create_dir_all(dir.join("specs/9-x")).unwrap();
    std::fs::write(dir.join("specs/9-x/tasks.md"), "- [ ] T1 x\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "a task"]);
    let delta = delta_of(&dir, "specs/9-x").unwrap();
    assert!(delta.judged.is_empty() && delta.committed.is_empty());
}

// 468 T02: an Edit's full lines read from its file after the edit - the text around it on its first and last line taken in - and
// none where its place is not known (empty, not found, found twice).
#[test]
fn an_edit_names_the_full_lines_it_added_and_cut() {
    use super::{edit_lines_of, line_digest};
    let d = |l: &[&str]| l.iter().map(|s| line_digest(s)).collect::<BTreeSet<_>>();
    let after = "a: one\nb: TWO and\nmore\n\nc: three\n";
    let got = edit_lines_of(after, "two", "TWO and\nmore").unwrap();
    assert_eq!(got.adds, d(&["b: TWO and", "more"]));
    assert_eq!(got.cuts, d(&["b: two"]));
    // a line the edit kept is neither, a blank line never named
    let got = edit_lines_of(after, "a: one\nb: x", "a: one\nb: TWO and\nmore\n").unwrap();
    assert_eq!(got.adds, d(&["b: TWO and", "more"]));
    assert_eq!(got.cuts, d(&["b: x"]));
    assert!(edit_lines_of(after, "x", "").is_none());
    assert!(edit_lines_of(after, "x", "absent").is_none());
    assert!(edit_lines_of(after, "x", "e").is_none());
}

// `git diff -U0` read per file: its added and cut lines, a deleted file under its old path, a header's `+++` and `---` never a line.
#[test]
fn a_diff_is_read_per_file_by_its_changed_lines() {
    use super::{diff_lines, line_digest};
    let diff = "diff --git a/m b/m\nindex 1..2 100644\n--- a/m\n+++ b/m\n@@ -1 +1,2 @@\n-old\n+new\n+   \n+++ plus\n\
                diff --git a/gone b/gone\ndeleted file mode 100644\n--- a/gone\n+++ /dev/null\n@@ -1 +0,0 @@\n-was\n\\ No newline at end of file\n";
    let got = diff_lines(diff);
    assert_eq!(
        got["m"].adds,
        [line_digest("new"), line_digest("++ plus")].into()
    );
    assert_eq!(got["m"].cuts, [line_digest("old")].into());
    assert_eq!(got["gone"].cuts, [line_digest("was")].into());
    assert!(got["gone"].adds.is_empty());
}

// An edit naming its lines touches a file only where the delta's diff adds or cuts one; a shell write, a line naming none, and a
// file the diff read names nothing of are held by time as before.
#[test]
fn an_edit_naming_its_lines_touches_only_a_diff_carrying_one() {
    use super::{line_digest, Lines};
    let dir = l7r_base::tempdir::TempDir::new("touch-named");
    let t = r#""ev":"PostToolUse","task":"T1","t":"2026-11-25T10:00:00Z""#;
    let a = line_digest("mine");
    let write = |lines: &[String]| std::fs::write(dir.join("9-x.jsonl"), lines.join("\n")).unwrap();
    let mut delta = Delta::default();
    for f in ["a.rs", "b.rs"] {
        delta.judged.insert(f.to_owned());
        delta.landed.insert(f.to_owned(), 1_795_514_400);
        delta.committed.insert(f.to_owned(), 1_795_687_200);
    }
    delta.lines.insert(
        "a.rs".to_owned(),
        Lines {
            adds: [line_digest("theirs")].into(),
            cuts: BTreeSet::new(),
        },
    );
    let ask = || {
        touched(&dir, "9-x", &["/t/".to_owned()], &delta, &|x: &str| {
            x == "T1"
        })
    };
    write(&[format!(
        r#"{{{t},"cat":"edit","path":"/t/a.rs","adds":["{a}"],"cuts":[]}}"#
    )]);
    assert!(ask().is_empty());
    write(&[format!(
        r#"{{{t},"cat":"edit","path":"/t/a.rs","adds":["{}"],"cuts":[]}}"#,
        line_digest("theirs")
    )]);
    assert_eq!(ask()["a.rs"].0, "T1");
    // b.rs: the diff read named no line of it
    write(&[format!(
        r#"{{{t},"cat":"edit","path":"/t/b.rs","adds":["{a}"],"cuts":[]}}"#
    )]);
    assert_eq!(ask()["b.rs"].0, "T1");
    for line in [
        format!(r#"{{{t},"cat":"edit","path":"/t/a.rs","adds":[],"cuts":[]}}"#),
        format!(r#"{{{t},"cat":"edit","path":"/t/a.rs","adds":["{a}"]}}"#),
        format!(r#"{{{t},"cat":"other tool","writes":["/t/a.rs"],"adds":["{a}"],"cuts":[]}}"#),
    ] {
        write(&[line.clone()]);
        assert_eq!(ask()["a.rs"].0, "T1", "{line}");
    }
}

// `delta_of` reads the delta's diff by lines.
#[test]
fn a_delta_carries_its_diff_by_lines() {
    let dir = l7r_base::tempdir::TempDir::new("touch-delta-lines");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join("m"), "base\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "base"]);
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(dir.join("m"), "base\nmine\n").unwrap();
    git(&dir, &["commit", "-q", "-am", "mine"]);
    let delta = delta_of(&dir, "specs/9-x").unwrap();
    assert_eq!(delta.lines["m"].adds, [super::line_digest("mine")].into());
}

// 477 T329: a feature's plan rolled over into `plan/` parts - a part is sectioned as plan.md is, so no task's edit holds it; another
// feature's part and another file under the feature are judged.
#[test]
fn a_rolled_over_plan_s_part_is_sectioned() {
    let names = [
        "specs/477-x/plan.md",
        "specs/477-x/plan/01-t01.md",
        "specs/451-x/plan/01-t01.md",
        "specs/477-x/plan/notes.txt",
        "rust/a.rs",
    ]
    .map(str::to_owned);
    let got: Vec<String> = super::judged(names.to_vec(), "specs/477-x")
        .into_iter()
        .collect();
    assert_eq!(
        got,
        [
            "rust/a.rs",
            "specs/451-x/plan/01-t01.md",
            "specs/477-x/plan/notes.txt"
        ]
    );
}

// 477 T330: a rolled-over tasks.md's part is sectioned as tasks.md is; another feature's, or a file beside the parts, is judged.
#[test]
fn a_rolled_over_tasks_md_s_part_is_sectioned() {
    let names = [
        "specs/477-x/tasks.md",
        "specs/477-x/tasks/01-t01.md",
        "specs/451-x/tasks/01-t01.md",
        "specs/477-x/tasks/notes.txt",
    ]
    .map(str::to_owned);
    let got: Vec<String> = super::judged(names.to_vec(), "specs/477-x")
        .into_iter()
        .collect();
    assert_eq!(
        got,
        ["specs/451-x/tasks/01-t01.md", "specs/477-x/tasks/notes.txt"]
    );
}
