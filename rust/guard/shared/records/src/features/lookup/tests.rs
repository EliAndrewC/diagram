// The one lookup: the same reference asked of features whose tasks are lines, of ones whose tasks are files and of a tree where some
// stand twice, each from the working tree and from its commit.

use super::*;
use crate::features::numbered::{numbered, Reader};
use karo_os::tempdir::TempDir;

mod e2e;

const OPEN_SPEC: &str = "# A\n\n**Status**: Open\n";
const DONE_SPEC: &str = "# A\n\n**Status**: Withdrawn\n";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// Would catch: a directory that a link stands for listed as a file, so that a feature or a task's folder kept by a link is lost.
#[test]
fn a_linked_directory_is_listed_as_the_directory_it_stands_for() {
    let dir = TempDir::new("lookup-linked");
    put(dir.path(), "real/a.md", "");
    std::os::unix::fs::symlink("real", dir.path().join("linked")).unwrap();
    put(dir.path(), "b.md", "");
    let mut listed = super::at::entries(dir.path());
    listed.sort();
    let want = [("b.md", false), ("linked", true), ("real", true)];
    assert_eq!(listed, want.map(|(n, d)| (n.to_owned(), d)));
}

// A repository holding `files`, committed.
fn repo(tag: &str, files: &[(&str, &str)]) -> TempDir {
    let d = TempDir::new(&format!("lookup-{tag}"));
    for (rel, text) in files {
        put(&d, rel, text);
    }
    for words in [
        &["init", "-q"][..],
        &["add", "-A"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    ] {
        assert!(karo_os::testkit::git::run(&d.to_string_lossy(), words).ok());
    }
    d
}

// Catches a commit's features listed again for each feature asked, and a branch's kept once it has moved.
#[test]
fn a_commit_is_listed_once_and_a_branch_each_time() {
    let d = repo("kept", &[("specs/open/features/001-a/spec.md", OPEN_SPEC)]);
    let git = |words: &[&str]| karo_os::testkit::git::run(&d.to_string_lossy(), words);
    let head = git(&["rev-parse", "HEAD"]).out.trim().to_owned();
    let count = |rev: &str| features(At::Rev(d.path(), rev), Which::All).unwrap().len();
    assert_eq!((count(&head), count("HEAD")), (1, 1));
    put(&d, "specs/open/features/002-b/spec.md", OPEN_SPEC);
    assert!(git(&["add", "-A"]).ok());
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    assert!(git(&[&who[..], &["commit", "-qm", "b"]].concat()).ok());
    let started = std::rc::Rc::new(std::cell::Cell::new(0));
    let one_more = std::rc::Rc::clone(&started);
    let before = karo_os::spawn::answering(Some(std::rc::Rc::new(move |_, _| {
        one_more.set(one_more.get() + 1);
        None
    })));
    let again = (count(&head), started.get(), count("HEAD"));
    karo_os::spawn::answering(before);
    assert_eq!(again, (1, 0, 2));
}

// Would catch: a branch's features listed for each feature asked of one reading of the branches, and a branch that moved read as it stood.
#[test]
fn a_branch_is_listed_once_a_reading() {
    let d = repo(
        "reading",
        &[("specs/open/features/001-a/spec.md", OPEN_SPEC)],
    );
    let git = |words: &[&str]| karo_os::testkit::git::run(&d.to_string_lossy(), words);
    let mark = || assert!(git(&["update-ref", karo_text::names::STAGING, "HEAD"]).ok());
    let count = || {
        let at = At::Rev(d.path(), karo_text::names::STAGING);
        features(at, Which::All).unwrap().len()
    };
    mark();
    let reading = karo_os::ref_tips::Reading::begin();
    assert_eq!(count(), 1);
    let started = std::rc::Rc::new(std::cell::Cell::new(0));
    let one_more = std::rc::Rc::clone(&started);
    let before = karo_os::spawn::answering(Some(std::rc::Rc::new(move |_, _| {
        one_more.set(one_more.get() + 1);
        None
    })));
    let again = (count(), started.get());
    karo_os::spawn::answering(before);
    assert_eq!(again, (1, 0));
    put(&d, "specs/open/features/002-b/spec.md", OPEN_SPEC);
    assert!(git(&["add", "-A"]).ok());
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    assert!(git(&[&who[..], &["commit", "-qm", "b"]].concat()).ok());
    mark();
    drop(reading);
    assert_eq!(count(), 2);
}

// The tasks as lines: 498 open with an archive, 042 withdrawn, the two 196s, a moved task's map.
fn lines() -> TempDir {
    let list = "# T\n\n- [x] T02 two\n- [x] T06 six\n- [x] T07 seven\n- [ ] T08 eight\n";
    repo(
        "lines",
        &[
            ("specs/closed/features/042-old/spec.md", DONE_SPEC),
            ("specs/closed/features/196-grove/spec.md", DONE_SPEC),
            ("specs/closed/features/196-ratchets/spec.md", OPEN_SPEC),
            (
                "specs/closed/features/196-ratchets/tasks.md",
                "- [x] T1 a\n",
            ),
            ("specs/open/features/498-tasks/spec.md", OPEN_SPEC),
            ("specs/open/features/498-tasks/tasks.md", list),
            (
                "specs/open/features/498-tasks/tasks-done.md",
                "# Done\n\n- [x] T01 one\n- [x] T07 seven\n",
            ),
            (
                "specs/open/features/498-tasks/archive/index.json",
                r#"{"parts": {"tasks-done.md": ["tasks-done/001-T00-T00.md"]}}"#,
            ),
            (
                "specs/open/features/498-tasks/archive/tasks-done/001-T00-T00.md",
                "- [x] T00 zero\n",
            ),
            (
                "specs/task-map.tsv",
                "042 T3\t498 T06\t2026-12-16\n494 T12\tS118\t2026-12-20\n",
            ),
        ],
    )
}

// The new layout: 498 open with its tasks as files, 042 closed, a standalone task in each folder.
fn moved() -> TempDir {
    repo(
        "moved",
        &[
            ("specs/open/features/498-tasks/spec.md", OPEN_SPEC),
            ("specs/open/features/498-tasks/tasks/F498.T06.md", "---\n"),
            ("specs/open/features/498-tasks/tasks/F497.T09.md", "---\n"),
            (
                "specs/open/features/498-tasks/tasks/closed/F498.T02.md",
                "---\n",
            ),
            (
                "specs/open/features/498-tasks/tasks/closed/deep/F498.T03.md",
                "---\n",
            ),
            ("specs/open/standalone-tasks/S118.md", "---\n"),
            ("specs/open/standalone-tasks/notes.md", "x\n"),
            ("specs/closed/features/042-old/spec.md", OPEN_SPEC),
            ("specs/closed/standalone-tasks/S7.md", "---\n"),
            (
                "specs/task-map.tsv",
                "494 T12\tS118\t2026-12-20\n494 T13\t498 T06\t2026-12-20\n",
            ),
        ],
    )
}

// Things in two places, 498 and S5; and 497 in `specs/` itself, where no feature stands.
fn twice() -> TempDir {
    repo(
        "twice",
        &[
            ("specs/497-lane/tasks.md", "- [ ] T01 a\n"),
            (
                "specs/closed/features/498-tasks/tasks.md",
                "- [ ] T06 six\n",
            ),
            ("specs/open/features/498-tasks/tasks/F498.T06.md", "---\n"),
            ("specs/open/standalone-tasks/S5.md", "---\n"),
            ("specs/closed/standalone-tasks/S5.md", "---\n"),
            ("specs/closed/features/042-old/spec.md", DONE_SPEC),
            ("specs/open/features/499-dup/tasks.md", "- [x] T04 a\n"),
            ("specs/open/features/499-dup/tasks/F499.T4.md", "---\n"),
        ],
    )
}

// `ask` answered by the tree and by its commit, which must agree.
fn both<T: PartialEq + fmt::Debug>(root: &Path, ask: impl Fn(At) -> T) -> T {
    let tree = ask(At::Tree(root));
    assert_eq!(tree, ask(At::Rev(root, "HEAD")));
    tree
}

// The miss `asked` ends in, its sentence shorn of where it was asked (the tree's and the revision's differ there alone).
fn miss<T: fmt::Debug>(asked: Result<T, Missed<T>>) -> String {
    let said = asked.unwrap_err().to_string();
    said.replace(" in this tree", "").replace(" at HEAD", "")
}

#[test]
fn a_feature_is_found_by_every_form_of_its_reference_in_each_layout() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    for tree in [lines(), moved()] {
        for reference in [
            "498",
            "0498",
            "F498",
            "498-tasks",
            "F498.T06",
            "498 T06",
            "specs/498-tasks",
            "specs/498-tasks/plan.md",
            "specs/closed/features/498-tasks/tasks/F498.T06.md",
            "/karo/.worktrees/b1/specs/498-an-earlier-name/",
        ] {
            let found = both(&tree, |at| feature(at, reference).unwrap());
            assert_eq!(found.name, "498-tasks", "{reference}");
            assert_eq!(found.path, "specs/open/features/498-tasks", "{reference}");
        }
    }
    let doubled = twice();
    let old = both(&doubled, |at| feature(at, "42").unwrap());
    assert_eq!(
        (old.path.as_str(), old.folder),
        ("specs/closed/features/042-old", Folder::Closed)
    );
}

// Would catch: a directory put in `specs/` itself taken for a feature again, by a listing or by its name; and its path, written in a text
// before the features moved, no longer read as the feature of its number.
#[test]
fn a_directory_of_the_spec_root_itself_is_no_feature_and_its_old_path_still_names_one() {
    let doubled = twice();
    let none = "no feature 497";
    assert_eq!(both(&doubled, |at| miss(feature(at, "497"))), none);
    let by_path = "specs/497-lane/tasks.md";
    assert_eq!(
        both(&doubled, |at| miss(feature(at, by_path))),
        "no feature 497-lane"
    );
    assert_eq!(dir_named(&doubled, "497-lane"), None);
    let moved = moved();
    let old = both(&moved, |at| feature(at, "specs/498-tasks/plan.md").unwrap());
    assert_eq!(old.path, "specs/open/features/498-tasks");
}

#[test]
fn a_number_found_twice_or_nowhere_is_said_and_a_name_tells_two_apart() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let lines = lines();
    let two = "feature 196 is found twice: 196-grove (closed), 196-ratchets (closed)";
    assert_eq!(both(&lines, |at| miss(feature(at, "196"))), two);
    assert_eq!(both(&lines, |at| miss(task(at, "196 T1"))), two);
    assert_eq!(both(&lines, |at| miss(file(at, "196", "spec.md"))), two);
    assert!(matches!(
        path(At::Tree(&lines), "196"),
        Err(Missed::Many(all, _)) if all == ["specs/closed/features/196-grove", "specs/closed/features/196-ratchets"]
    ));
    let named = both(&lines, |at| feature(at, "196-grove").unwrap());
    assert_eq!(named.path, "specs/closed/features/196-grove");
    assert_eq!(
        both(&lines, |at| miss(feature(at, "777"))),
        "no feature 777"
    );
    assert_eq!(
        both(&twice(), |at| miss(feature(at, "498"))),
        "feature 498 is found twice: 498-tasks (closed), 498-tasks (open)"
    );
    let at = At::Rev(&lines, "HEAD");
    assert_eq!(
        feature(at, "777").unwrap_err().to_string(),
        "no feature 777 at HEAD"
    );
    let three = one(vec![1, 2, 3], at, "task S1", ToString::to_string);
    assert_eq!(miss(three), "task S1 is found 3 times: 1, 2, 3");
}

#[test]
fn a_file_in_a_feature_is_named_by_its_number() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let want = Word::Feature {
        key: "498".to_owned(),
        file: "spec.md".to_owned(),
    };
    assert_eq!(word("F498/spec.md"), Some(want));
    let path = super::path(At::Tree(&lines()), "F498/spec.md").unwrap();
    let (dir, name) = path.rsplit_once('/').unwrap();
    assert!(dir.starts_with("specs/open/features/498-") && name == "spec.md");
    assert_eq!(super::in_numbered("Fx/spec.md"), None);
    assert_eq!(super::in_numbered("F498/"), None);
}

// The words the push's check gives for one of two features that share a number are read back: a file's, else refused, and a task's,
// else its feature found twice.
#[test]
fn a_file_or_a_task_of_one_of_two_features_with_one_number_is_named_by_its_directory() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let lines = lines();
    let form = |t| numbered(t, Reader::Human, &|n| n == "196");
    let file = form("specs/closed/features/196-ratchets/spec.md");
    assert_eq!(file, "196-ratchets/spec.md");
    let found = both(&lines, |at| super::path(at, &file).unwrap());
    assert_eq!(found, "specs/closed/features/196-ratchets/spec.md");
    let named = form("specs/closed/features/196-ratchets/tasks/F196.T1.md");
    assert_eq!(named, "196-ratchets.T1");
    let found = both(&lines, |at| task(at, &named).unwrap().path);
    assert_eq!(found, "specs/closed/features/196-ratchets/tasks.md");
    for not in ["2026-12-25/a.md", "196-/a.md", "100-200/a.md", "196-x/"] {
        assert_eq!(super::in_numbered(not), None, "{not}");
    }
}

#[test]
fn what_is_no_reference_of_the_kind_asked_is_said() {
    let lines = lines();
    let at = At::Tree(&lines);
    for not in [
        "",
        "T06",
        "F498 T06",
        "Fx",
        "498x",
        "S",
        "docs/x.md",
        "specs/task-map.tsv",
        "specs/notes/a.md",
    ] {
        assert_eq!(word(not), None, "{not}");
        let said = miss(feature(at, not));
        assert_eq!(said, no_word(not));
        assert_eq!(miss(task(at, not)), said);
    }
    assert_eq!(
        miss(feature(at, "S7")),
        "S7 is a standalone task, of no feature"
    );
    assert_eq!(
        miss(file(at, "S7", "a")),
        "S7 is a standalone task, of no feature"
    );
    assert_eq!(
        miss(task(at, "498")),
        "498 is a feature, not a task: F498.T06 or 498 T06 names a task of one"
    );
}

#[test]
fn a_finished_task_is_found_as_a_line_of_each_list() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let lines = lines();
    for (reference, at, open) in [
        (
            "F498.T06",
            ("specs/open/features/498-tasks/tasks.md", 4, "- [x] T06 six"),
            false,
        ),
        (
            "498 T6",
            ("specs/open/features/498-tasks/tasks.md", 4, "- [x] T06 six"),
            false,
        ),
        (
            "498 T02",
            ("specs/open/features/498-tasks/tasks.md", 3, "- [x] T02 two"),
            false,
        ),
        (
            "498 T01",
            (
                "specs/open/features/498-tasks/tasks-done.md",
                3,
                "- [x] T01 one",
            ),
            false,
        ),
        (
            "498 T00",
            (
                "specs/open/features/498-tasks/archive/tasks-done/001-T00-T00.md",
                1,
                "- [x] T00 zero",
            ),
            false,
        ),
        // the old reference of a moved task
        (
            "42 T3",
            ("specs/open/features/498-tasks/tasks.md", 4, "- [x] T06 six"),
            false,
        ),
    ] {
        // the map writes its feature as its directory does
        let reference = if reference == "42 T3" {
            "042 T3"
        } else {
            reference
        };
        let t = both(&lines, |from| task(from, reference).unwrap());
        assert_eq!((t.path.as_str(), t.open), (at.0, open), "{reference}");
        assert_eq!(t.place, Place::Line(at.1, at.2.to_owned()), "{reference}");
        assert_eq!(t.feature.unwrap().name, "498-tasks");
    }
    assert_eq!(
        both(&lines, |at| miss(task(at, "498 T07"))),
        "task F498.T07 is found twice: tasks.md line 5, tasks-done.md line 4"
    );
    // an open task's line is no task
    for id in ["T99", "T08"] {
        let asked = format!("F498.{id}");
        assert_eq!(
            both(&lines, |at| miss(task(at, &asked))),
            format!("no task {asked}")
        );
    }
    assert_eq!(
        both(&lines, |at| miss(task(at, "777 T1"))),
        "no feature 777"
    );
}

#[test]
fn a_task_is_found_as_its_own_file_and_by_its_old_reference() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let moved = moved();
    let home = "specs/open/features/498-tasks/tasks";
    let open = format!("{home}/F498.T06.md");
    let closed = format!("{home}/closed/F498.T02.md");
    for (reference, path, id, open) in [
        ("F498.T06", open.as_str(), "T06", true),
        ("F498.T6.md", &open, "T06", true),
        ("494 T13", &open, "T06", true),
        // an old path to a task since finished
        ("specs/498-tasks/tasks/F498.T02.md", &closed, "T02", false),
        ("S118", "specs/open/standalone-tasks/S118.md", "S118", true),
        (
            "494 T12",
            "specs/open/standalone-tasks/S118.md",
            "S118",
            true,
        ),
        (
            "specs/open/standalone-tasks/S7.md",
            "specs/closed/standalone-tasks/S7.md",
            "S7",
            false,
        ),
    ] {
        let t = both(&moved, |at| task(at, reference).unwrap());
        assert_eq!((t.path.as_str(), t.open), (path, open), "{reference}");
        assert_eq!((t.id.as_str(), &t.place), (id, &Place::File));
        assert_eq!(t.feature.is_none(), id.starts_with('S'));
        assert_eq!(both(&moved, |at| super::path(at, reference).unwrap()), path);
    }
    // a file of another feature's number and one deeper than `closed/` are no task of it
    assert_eq!(
        both(&moved, |at| miss(task(at, "498 T09"))),
        "no task F498.T09"
    );
    assert_eq!(
        both(&moved, |at| miss(task(at, "498 T03"))),
        "no task F498.T03"
    );
    assert_eq!(both(&moved, |at| miss(task(at, "S8"))), "no task S8");
    let doubled = twice();
    assert_eq!(
        both(&doubled, |at| miss(task(at, "S05"))),
        "task S05 is found twice: open, closed"
    );
    assert_eq!(
        both(&doubled, |at| miss(task(at, "499 T04"))),
        "task F499.T04 is found twice: tasks.md line 1, tasks/F499.T4.md"
    );
    assert!(both(&doubled, |at| {
        matches!(path(at, "S5"), Err(Missed::Many(all, _)) if all.len() == 2)
    }));
}

#[test]
fn a_file_is_found_by_its_feature_s_number_and_its_name() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let home = "specs/open/features/498-tasks";
    for tree in [lines(), moved()] {
        let spec = format!("{home}/spec.md");
        assert_eq!(both(&tree, |at| file(at, "498", "spec.md").unwrap()), spec);
        assert_eq!(
            both(&tree, |at| file(at, "F498.T06", "spec.md").unwrap()),
            spec
        );
        assert_eq!(
            both(&tree, |at| path(at, "specs/498-tasks/spec.md").unwrap()),
            spec
        );
        assert_eq!(both(&tree, |at| path(at, "498").unwrap()), home);
        assert_eq!(
            both(&tree, |at| miss(file(at, "498", "none.md"))),
            "feature 498-tasks has no none.md"
        );
    }
}

#[test]
fn the_features_are_listed_open_closed_or_all_in_number_order() {
    let names = |root: &Path, which| {
        both(root, |at| features(at, which).unwrap())
            .into_iter()
            .map(|f| f.name)
            .collect::<Vec<_>>()
    };
    let lines = lines();
    assert_eq!(
        names(&lines, Which::All),
        ["042-old", "196-grove", "196-ratchets", "498-tasks"]
    );
    assert_eq!(names(&lines, Which::Open), ["498-tasks"]);
    assert_eq!(
        names(&lines, Which::Closed),
        ["042-old", "196-grove", "196-ratchets"]
    );
    // the folder rules, whatever the Status says
    let moved = moved();
    assert_eq!(names(&moved, Which::Open), ["498-tasks"]);
    assert_eq!(names(&moved, Which::Closed), ["042-old"]);
    let doubled = twice();
    assert_eq!(
        names(&doubled, Which::All),
        ["042-old", "498-tasks", "498-tasks", "499-dup"]
    );
    assert_eq!(
        dirs(&doubled.join("specs"))[0],
        doubled.join("specs/closed/features/042-old")
    );
    assert!(dirs(&doubled.join("none")).is_empty());
}

#[test]
fn a_revision_that_cannot_be_read_is_said_never_read_as_empty() {
    let lines = lines();
    let at = At::Rev(&lines, "no-such-rev");
    let unread =
        |said: String| assert!(said.starts_with("git cannot list no-such-rev: "), "{said}");
    unread(features(at, Which::Open).unwrap_err());
    unread(miss(task(at, "S118")));
    for m in [file(at, "498", "spec.md"), path(at, "498 T06")] {
        assert!(matches!(&m, Err(Missed::Unread(_))), "{m:?}");
        unread(miss(m));
    }
    let nowhere = TempDir::new("lookup-no-git").join("gone");
    assert!(features(At::Rev(&nowhere, "HEAD"), Which::All).is_err());
    // git itself not started: no program takes a word holding a NUL
    let said = features(At::Rev(&lines, "no\0rev"), Which::All).unwrap_err();
    assert!(said.starts_with("git cannot list no\0rev: "), "{said}");
}

#[test]
fn a_path_is_read_by_its_own_words() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let at = |p: &'static str| read(p).map(|r| (r.unit.name(), r.home, r.file, r.folder));
    let (open, closed) = (Some(Folder::Open), Some(Folder::Closed));
    assert_eq!(
        at("specs/498-x/plan/01-t01.md"),
        Some(("498-x", "specs/498-x", "plan/01-t01.md", None))
    );
    assert_eq!(
        at("./specs/498-x/"),
        Some(("498-x", "specs/498-x", "", None))
    );
    assert_eq!(
        at("specs/open/features/498-x/spec.md"),
        Some(("498-x", "specs/open/features/498-x", "spec.md", open))
    );
    assert_eq!(
        at("specs/closed/standalone-tasks/S7.md"),
        Some(("S7", "specs/closed/standalone-tasks/S7.md", "", closed))
    );
    for not in [
        "specs",
        "specs/",
        "specs//a",
        "specs/task-map.tsv",
        "specs/open",
        "specs/open/features",
        "specs/open/features/",
        "specs/open/other/498-x/a",
        "specs/open/standalone-tasks/notes.md",
        "specs/open/standalone-tasks/a/S7.md",
        "specsx/498-x/a",
        "docs/specs/498-x/a",
    ] {
        assert_eq!(at(not), None, "{not}");
    }
    let inside = |p: &'static str| read_in(p).map(|r| (r.unit.name(), r.file));
    assert_eq!(
        inside("/c/specs/trees/specs/498-x/a.md"),
        Some(("498-x", "a.md"))
    );
    assert_eq!(
        inside("/c/specs/open/standalone-tasks/S7.md"),
        Some(("S7", ""))
    );
    assert_eq!(inside("/c/specs/scratch/a.md"), Some(("scratch", "a.md")));
    assert_eq!(inside("/c/myspecs/498-x/a.md"), None);
}

#[test]
fn a_new_feature_or_task_is_written_where_the_tree_keeps_them() {
    assert_eq!(home(Kind::Feature), "specs/open/features");
    assert_eq!(home(Kind::Standalone), "specs/open/standalone-tasks");
    let moved = moved();
    let f = feature(At::Tree(&moved), "498").unwrap();
    assert_eq!(home(Kind::Task(&f)), "specs/open/features/498-tasks/tasks");
}

#[test]
fn a_directory_s_name_or_a_kept_path_finds_it_after_the_move() {
    // Asserts FEATURE_NAMED_BY_NUMBER.one_lookup.
    let (lines, moved) = (lines(), moved());
    assert_eq!(
        dir_named(&lines, "498-tasks"),
        Some(lines.join("specs/open/features/498-tasks"))
    );
    let now = moved.join("specs/open/features/498-tasks");
    assert_eq!(dir_named(&moved, "498-tasks"), Some(now.clone()));
    assert_eq!(dir_named(&moved, "498"), None);
    assert_eq!(dir_named(&moved, ""), None);
    assert_eq!(dir_at(&moved, "specs/498-tasks"), now);
    assert_eq!(
        dir_at(&lines, "specs/498-tasks"),
        lines.join("specs/open/features/498-tasks")
    );
    assert_eq!(dir_at(&lines, "specs/777-x"), lines.join("specs/777-x"));
    // the pointer's path: found by its feature even where the old directory was left behind, as written where nothing answers
    std::fs::create_dir_all(moved.join("specs/498-tasks")).unwrap();
    let here = "specs/open/features/498-tasks";
    assert_eq!(pointed(&moved, "specs/498-tasks/"), here);
    assert_eq!(pointed(&moved, here), here);
    assert_eq!(pointed(&moved, "specs/777-x/"), "specs/777-x");
    assert_eq!(pointed(&moved, ""), "");
    for (d, root, rel) in [
        ("/r/specs/1-a", "/r", "specs/1-a"),
        (
            "/r/specs/open/features/1-a",
            "/r",
            "specs/open/features/1-a",
        ),
        (
            "/r/specs/closed/features/1-a",
            "/r",
            "specs/closed/features/1-a",
        ),
        ("specs/1-a", ".", "specs/1-a"),
        ("/r/features/1-a", "/r", "features/1-a"),
    ] {
        let want = (PathBuf::from(root), rel.to_owned());
        assert_eq!(place_of(Path::new(d)), want, "{d}");
    }
}

// Catches a standalone task's change that asks after no started task, and a path of no task that asks after one.
#[test]
fn a_changed_path_names_the_directory_whose_started_tasks_hold_it() {
    const HOME: &str = "specs/open/standalone-tasks";
    for (path, want) in [
        ("specs/498-a/plan.md", Some("specs/498-a")),
        (
            "specs/open/features/498-a/tasks/F498.T1.md",
            Some("specs/open/features/498-a"),
        ),
        ("specs/open/standalone-tasks/S7.md", Some(HOME)),
        ("specs/closed/standalone-tasks/S7.md", Some(HOME)),
        ("specs/open/standalone-tasks/plan-review.json", Some(HOME)),
        ("specs/498-a", None),
        (HOME, None),
        ("specs/open/standalone-tasks-old/x", None),
        ("rust/x.rs", None),
    ] {
        assert_eq!(holder_of(path).as_deref(), want, "{path}");
    }
}

// Catches a standalone task that was moved read as found nowhere, so a wait on it by its old id never met.
#[test]
fn a_standalone_task_that_moved_is_found_where_it_is_now() {
    let tree = repo(
        "lone-moved",
        &[
            ("specs/open/features/498-tasks/spec.md", OPEN_SPEC),
            ("specs/open/features/498-tasks/tasks/F498.T06.md", "---\n"),
            ("specs/open/standalone-tasks/S9.md", "---\n"),
            (
                "specs/task-map.tsv",
                "S5\t498 T06\t2026-12-25\nS6\t498 T07\t2026-12-25\n498 T07\tS9\t2026-12-25\n",
            ),
        ],
    );
    let path = |id: &str| both(&tree, |at| task(at, id).unwrap().path);
    assert_eq!(
        path("S5"),
        "specs/open/features/498-tasks/tasks/F498.T06.md"
    );
    // out of the standalone tasks and back among them
    assert_eq!(path("S6"), "specs/open/standalone-tasks/S9.md");
    assert_eq!(path("S9"), "specs/open/standalone-tasks/S9.md");
}
