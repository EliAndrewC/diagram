// A roll-over whose `git add` fails says so: each writer of the archive under a held index lock.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::super::{history_parts, plan_parts, request, size_row};

// `git <args>` in `at`, asserted to succeed.
fn git_in(at: &Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&at.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}");
    said.out
}

// A committed repository holding feature directory `999-scratch` with `files`, each its feature-relative path and text.
fn world(tag: &str, files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("locked-{tag}"));
    let d = t.join("999-scratch");
    for (rel, text) in files {
        let at = d.join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    git_in(t.path(), &["init", "-q", "-b", "main"]);
    commit(t.path());
    (t, d)
}

fn commit(root: &Path) {
    git_in(root, &["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git_in(root, &[&who[..], &["commit", "-qm", "a"]].concat());
}

// `run` with the index lock of the repository at `root` held: the error it must give, which names the lock.
fn refused<T: std::fmt::Debug>(root: &Path, run: impl FnOnce() -> Result<T, String>) {
    let lock = root.join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    let said = run();
    std::fs::remove_file(&lock).unwrap();
    let why = said.unwrap_err();
    assert!(why.contains("git add") && why.contains("index.lock"));
}

fn read(at: &Path) -> String {
    std::fs::read_to_string(at).unwrap()
}

fn untracked(d: &Path) -> String {
    git_in(d, &["ls-files", "--others"])
}

// Task `n`'s section of a plan.
fn section(n: usize) -> String {
    format!("### T{n} (a finding)\n\n{}\n\n", "word ".repeat(480))
}

fn sections(from: usize, to: usize) -> String {
    (from..=to).map(section).collect()
}

fn plan() -> String {
    format!("# Plan\n\n## Task sections\n\n{}", sections(1, 16))
}

// A plan's roll-over under a held lock leaves the plan whole and no part behind, so what a filing then commits lists nothing it
// lacks; the same roll-over run again does it all, staged.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_roll_over_refused_the_index_leaves_the_plan_whole_and_runs_again() {
    let text = plan();
    let (t, d) = world("plan", &[("plan.md", &text)]);
    refused(t.path(), || plan_parts::write(&d));
    assert_eq!(read(&d.join("plan.md")), text);
    assert_eq!(untracked(&d), "");
    assert!(!plan_parts::write(&d).unwrap().is_empty());
    assert_eq!(plan_parts::full(&d), text);
    assert_eq!(untracked(&d), "");
}

// The same of a part grown past the bar, whose new parts the plan's list names.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_part_s_roll_over_refused_the_index_leaves_the_part_whole_and_runs_again() {
    let (t, d) = world("part", &[("plan.md", &plan())]);
    let first = d.join(&plan_parts::write(&d).unwrap()[0]);
    let grown = read(&first) + &sections(90, 95);
    std::fs::write(&first, &grown).unwrap();
    commit(t.path());
    let (listed, whole) = (read(&d.join("plan.md")), plan_parts::full(&d));
    refused(t.path(), || plan_parts::write(&d));
    assert_eq!(read(&first), grown);
    assert_eq!(read(&d.join("plan.md")), listed);
    assert_eq!(untracked(&d), "");
    assert!(!plan_parts::write(&d).unwrap().is_empty());
    assert_eq!(plan_parts::full(&d), whole);
    assert_eq!(untracked(&d), "");
}

// A request's parts are numbered after those on disk, so one left behind would be read twice.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_request_s_split_refused_the_index_leaves_it_whole_and_runs_again() {
    let mut text = String::from("# Request\n\n");
    for n in 10..26 {
        text += &format!("## 2026-12-{n}\n\n{}\n\n", "word ".repeat(480));
    }
    let (t, d) = world("request", &[("request.md", &text)]);
    refused(t.path(), || request::write(&d));
    assert_eq!(read(&d.join("request.md")), text);
    assert_eq!(untracked(&d), "");
    assert!(!request::write(&d).unwrap().is_empty());
    assert_eq!(request::full(&d), text);
    assert_eq!(untracked(&d), "");
}

// A decision's history, whose parts are numbered after those on disk too: cut before its parts are staged, it would lose its oldest
// entries from the commit.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_history_s_roll_over_refused_the_index_leaves_it_whole_and_runs_again() {
    let entry = |n: usize| format!("## Entry {n}\n\n{}end\n", "word ".repeat(480));
    let text = (1..=10).map(entry).collect::<Vec<_>>().join("\n");
    let (t, d) = world("history", &[("history.md", &text)]);
    refused(t.path(), || history_parts::write(&d));
    assert_eq!(read(&d.join("history.md")), text);
    assert_eq!(untracked(&d), "");
    assert_eq!(history_parts::write(&d).unwrap(), ["history/01.md"]);
    let whole = read(&d.join("history/01.md")) + "\n" + &read(&d.join("history.md"));
    assert_eq!(whole, text);
    assert_eq!(untracked(&d), "");
}

// An emptied part dropped, and a section held twice kept once: files git tracks already, so the failure is said and no more.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_tidy_and_a_once_refused_the_index_say_so() {
    let list = |parts: &str| {
        format!(
            "# Plan\n\n{}\n{parts}{}\n\n",
            plan_parts::MARK,
            plan_parts::END
        )
    };
    let emptied = list("- `plan/01-t1.md`\n");
    let files = [("plan.md", emptied.as_str()), ("plan/01-t1.md", "")];
    let (t, d) = world("tidy", &files);
    refused(t.path(), || plan_parts::tidy(&d));
    let twice = list("- `plan/01-t1.md`\n- `plan/02-t1.md`\n");
    let (one, both) = (sections(1, 1), sections(1, 2));
    let files = [
        ("plan.md", twice.as_str()),
        ("plan/01-t1.md", one.as_str()),
        ("plan/02-t1.md", both.as_str()),
    ];
    let (t, d) = world("once", &files);
    refused(t.path(), || plan_parts::once(&d));
}

// A removed file's row, and a moved directory's.
// Asserts MARKDOWN_SIZE_CAPPED.baseline_shrinks.
#[test]
fn a_size_row_refused_the_index_says_so() {
    let (t, d) = world("row", &[("a.md", "x\n"), ("b.md", "x\n")]);
    let at = t.path().join(size_row::BASELINE);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let row = |rel: &str| format!("{{\"file\":\"999-scratch/{rel}\",\"bytes\":3}}\n");
    std::fs::write(&at, row("a.md") + &row("b.md")).unwrap();
    commit(t.path());
    refused(t.path(), || size_row::remove(&d.join("a.md")));
    refused(t.path(), || {
        size_row::moved(t.path(), "999-scratch", "998-y")
    });
}
