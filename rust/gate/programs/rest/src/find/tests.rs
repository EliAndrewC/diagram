// The shell's door to the one lookup: a path for a reference, an exit code for each way it finds no one answer, and a list of changed
// paths read without the disk.

use std::io::{self, Read};
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, held};
use karo_os::tempdir::TempDir;

use super::cli;

fn tree() -> TempDir {
    let d = TempDir::new("gate-find");
    for (rel, text) in [
        ("specs/open/features/196-a/spec.md", "x"),
        ("specs/open/features/196-b/spec.md", "x"),
        ("specs/open/features/498-tasks/tasks.md", "# Tasks\n"),
        (
            "specs/open/features/498-tasks/tasks/F498.T06.md",
            "---\nid: F498.T06\ntitle: six\ntype: Lane\n---\n",
        ),
        ("specs/open/standalone-tasks/S7.md", "---\n"),
    ] {
        std::fs::create_dir_all(d.join(rel).parent().unwrap()).unwrap();
        std::fs::write(d.join(rel), text).unwrap();
    }
    d
}

// The reply to `args` with `stdin`: stdout, stderr and the code.
fn find(root: &Path, args: &[&str], stdin: &str) -> (String, String, i32) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let r = cli(&args, &mut stdin.as_bytes(), root);
    (r.stdout, r.stderr, r.code)
}

#[test]
fn a_reference_prints_its_path_and_a_miss_its_code() {
    let d = tree();
    for (args, path) in [
        (&["498"][..], "specs/open/features/498-tasks"),
        (
            &["498", "tasks.md"],
            "specs/open/features/498-tasks/tasks.md",
        ),
        (
            &["498 T06"],
            "specs/open/features/498-tasks/tasks/F498.T06.md",
        ),
        (&["S7"], "specs/open/standalone-tasks/S7.md"),
    ] {
        assert_eq!(find(&d, args, ""), (format!("{path}\n"), String::new(), 0));
    }
    for (args, why, code) in [
        (&["777"][..], "no feature 777 in this tree", 1),
        (
            &["196"],
            "feature 196 is found twice in this tree: 196-a (open), 196-b (open)",
            3,
        ),
        (&["498 T9"], "no task F498.T9 in this tree", 1),
        (&["S7", "a.md"], "S7 is a standalone task, of no feature", 2),
    ] {
        let want = (String::new(), format!("karo-gate find: {why}\n"), code);
        assert_eq!(find(&d, args, ""), want);
    }
}

// Every task's own file is listed, a malformed one in its place with its fault.
#[test]
fn the_tasks_that_are_files_are_listed_the_malformed_ones_too() {
    let d = tree();
    std::fs::create_dir_all(d.join("specs/open/features/498-tasks/tasks/closed")).unwrap();
    for (rel, id) in [("", "F498.T08"), ("closed/", "F498.T01")] {
        let path = format!("specs/open/features/498-tasks/tasks/{rel}{id}.md");
        let good = format!("---\nid: {id}\ntitle: the {id}\ntype: Lane\n---\n");
        std::fs::write(d.join(path), good).unwrap();
    }
    let own = "F498.T06\topen\tsix\nF498.T08\topen\tthe F498.T08\nF498.T01\tclosed\tthe F498.T01\n";
    let bad = "S7\topen\tMALFORMED specs/open/standalone-tasks/S7.md: no line `---` ends its header within 40 lines\n";
    let every = find(&d, &["--tasks"], "");
    assert_eq!(every, (format!("{bad}{own}"), String::new(), 0));
    let one = find(&d, &["--tasks", "498"], "");
    assert_eq!(one, (own.to_owned(), String::new(), 0));
    let none = find(&d, &["--tasks", "777"], "");
    assert_eq!(none.1, "karo-gate find: no feature 777 in this tree\n");
    assert_eq!(none.2, 1);
    assert_eq!(find(&d, &["--tasks", "498", "499"], "").2, 2);
}

// The open tasks a conversion found or is told of are printed, and a feature that is not there refused, never answered with none.
#[test]
fn the_tasks_a_conversion_found_are_printed() {
    let d = tree();
    let asked = |f: &str, named: &str| find(&d, &["--found-by", f, "T9", named], "");
    // the tree's S7 is malformed, so it is listed with its path
    let (out, why, code) = asked("498", "T6");
    assert_eq!((why.as_str(), code), ("", 0));
    let bad = "498 T06 [touches: none] six\nS7 [malformed] specs/open/standalone-tasks/S7.md is no task's file: ";
    assert!(out.starts_with(bad), "{out}");
    let none = "karo-gate find: no feature 777 in this tree\n".to_owned();
    assert_eq!(asked("777", ""), (String::new(), none, 2));
}

#[test]
fn another_tree_or_a_revision_is_asked_by_its_option() {
    let (d, here) = (tree(), TempDir::new("gate-find-here"));
    let at = d.display().to_string();
    let asked = |more: &[&str]| find(&here, &[&["--root", &at], more].concat(), "");
    assert_eq!(asked(&["498"]).0, "specs/open/features/498-tasks\n");
    held(&d, &[]);
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-qm", "x"]);
    std::fs::remove_dir_all(d.join("specs/open/features/498-tasks")).unwrap();
    assert_eq!(asked(&["498"]).2, 1);
    assert_eq!(
        asked(&["--rev", "HEAD", "498"]).0,
        "specs/open/features/498-tasks\n"
    );
    let bad = asked(&["--rev", "none", "498"]);
    assert_eq!(bad.2, 2);
    assert!(
        bad.1.starts_with("karo-gate find: git cannot list none: "),
        "{}",
        bad.1
    );
}

#[test]
fn a_command_line_in_no_form_prints_the_usage() {
    let d = tree();
    for args in [
        &[][..],
        &["--rev"],
        &["--root"],
        &["a", "b", "c"],
        &["--bogus"],
        &["--paths", "x"],
        &["--found-by", "498"],
    ] {
        let (out, why, code) = find(&d, args, "");
        assert_eq!((out.as_str(), code), ("", 2), "{args:?}");
        assert!(why.starts_with("usage: karo-gate find "), "{why}");
    }
}

#[test]
fn changed_paths_are_read_in_both_layouts() {
    let given = "specs/498-a/plan.md\nrust/x.rs\nspecs/task-map.tsv\nspecs/closed/features/7-b/tasks/closed/F7.T1.md\nspecs/open/standalone-tasks/S7.md\n";
    let want = "498-a\tspecs/498-a\tplan.md\n7-b\tspecs/closed/features/7-b\ttasks/closed/F7.T1.md\nS7\tspecs/open/standalone-tasks/S7.md\t\n";
    assert_eq!(
        find(Path::new("/"), &["--paths"], given),
        (want.to_owned(), String::new(), 0)
    );
}

#[test]
fn a_stdin_that_cannot_be_read_is_said() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("gone"))
        }
    }
    let r = cli(&["--paths".to_owned()], &mut Broken, Path::new("/"));
    assert_eq!(
        (r.stderr.as_str(), r.code),
        ("karo-gate find: cannot read stdin: gone\n", 2)
    );
}

#[test]
fn the_directories_a_push_asks_after_are_named_once_each() {
    let given = "specs/498-a/plan.md\nspecs/498-a/spec.md\nrust/x.rs\nspecs/closed/standalone-tasks/S7.md\nspecs/open/standalone-tasks/S8.md\n";
    let want = "specs/498-a\nspecs/open/standalone-tasks\n";
    assert_eq!(
        find(Path::new("/"), &["--holders"], given),
        (want.to_owned(), String::new(), 0)
    );
}
