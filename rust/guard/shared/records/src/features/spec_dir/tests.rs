use std::path::Path;
use std::process::Command;

use super::*;
use karo_os::tempdir::TempDir;

fn mk(root: &Path, rel: &str) {
    std::fs::create_dir_all(root.join(rel)).unwrap();
    std::fs::write(root.join(rel).join("plan.md"), "a plan\n").unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}");
}

// Catches a caller sent to `specs/<name>` where the feature moved to `open/features/`.
#[test]
fn a_feature_is_found_in_either_layout() {
    let t = TempDir::new("spec-dir-either");
    let root = t.path();
    mk(root, "specs/open/features/451-x");
    mk(root, "specs/open/features/498-y");
    mk(root, "specs/closed/features/12-z");
    assert_eq!(dir(root, "451-x"), root.join("specs/open/features/451-x"));
    assert_eq!(dir(root, "498-y"), root.join("specs/open/features/498-y"));
    assert_eq!(rel(root, "12-z"), "specs/closed/features/12-z");
    assert_eq!(rel(root, "451-x"), "specs/open/features/451-x");
    // none stands: where a new one would be, so a caller's `is_dir()` is false
    assert_eq!(dir(root, "7-gone"), root.join("specs/open/features/7-gone"));
    assert_eq!(rel(root, "7-gone"), "specs/open/features/7-gone");
    assert_eq!(
        one(root, "498"),
        Some(root.join("specs/open/features/498-y"))
    );
    assert_eq!(
        one(root, "451-x"),
        Some(root.join("specs/open/features/451-x"))
    );
    assert_eq!(one(root, "9"), None);
    let names: Vec<String> = all(root).iter().map(|d| name(d)).collect();
    assert_eq!(names, ["12-z", "451-x", "498-y"]);
    assert_eq!(
        matching(root, "498"),
        [root.join("specs/open/features/498-y")]
    );
    assert_eq!(
        matching(root, "451-x"),
        [root.join("specs/open/features/451-x")]
    );
    assert!(matching(root, "45").is_empty());
    assert_eq!(name(Path::new("/")), "");
    assert_eq!(root_of(root), root.join("specs"));
    let moved = root.join("specs/open/features/498-y");
    assert_eq!(tree_of(&moved), (root.to_path_buf(), root.join("specs")));
    assert_eq!(
        tree_of(&root.join("specs/open/features/451-x")).1,
        root.join("specs")
    );
    assert_eq!(
        file(root, "498-y", "a.md"),
        root.join("specs/open/features/498-y/a.md")
    );
    assert_eq!(
        file_rel(root, "498-y", "a.md"),
        "specs/open/features/498-y/a.md"
    );
    assert_eq!(
        resolve(root, "specs/open/features/498-y/kept.jsonl"),
        root.join("specs/open/features/498-y/kept.jsonl")
    );
    assert_eq!(
        resolve(root, "specs/open/features/451-x/k"),
        root.join("specs/open/features/451-x/k")
    );
    assert_eq!(
        resolve(root, "specs/open/features/7-gone/k"),
        root.join("specs/open/features/7-gone/k")
    );
    assert_eq!(resolve(root, "docs/a.md"), root.join("docs/a.md"));
    assert_eq!(
        found(root, "specs/open/features/498-y/a/b.md"),
        "specs/open/features/498-y/a/b.md"
    );
    assert_eq!(
        found(root, "specs/open/features/498-y"),
        "specs/open/features/498-y"
    );
    // by its number, wherever it stands
    assert_eq!(
        found(root, "F498/a/b.md"),
        "specs/open/features/498-y/a/b.md"
    );
    assert_eq!(found(root, "F7/k"), "F7/k");
}

// Catches a revision read with today's layout alone.
#[test]
fn a_revision_names_its_features_where_they_stand() {
    let t = TempDir::new("spec-dir-rev");
    let root = t.path();
    git(root, &["init", "-q"]);
    mk(root, "specs/open/features/451-x");
    mk(root, "specs/open/features/498-y");
    git(root, &["add", "-A"]);
    git(
        root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "a",
        ],
    );
    assert_eq!(rel_at(root, "HEAD", "498"), "specs/open/features/498-y");
    assert_eq!(rel_at(root, "HEAD", "451-x"), "specs/open/features/451-x");
    assert_eq!(rel_at(root, "HEAD", "7-gone"), "specs/open/features/7-gone");
    assert_eq!(
        all_at(root, "HEAD"),
        ["specs/open/features/451-x", "specs/open/features/498-y"]
    );
    assert!(all_at(root, "no-such-rev").is_empty());
}

// Catches a changed path read by its first two words alone.
#[test]
fn a_path_is_read_in_either_layout() {
    assert_eq!(
        feature_of("specs/open/features/451-x/plan.md"),
        Some(("451-x", "plan.md"))
    );
    assert_eq!(
        feature_of("specs/open/features/498-y/tasks/F498.T06.md"),
        Some(("498-y", "tasks/F498.T06.md"))
    );
    assert_eq!(feature_of("specs/open/features/451-x"), Some(("451-x", "")));
    assert_eq!(feature_of("specs/open/standalone-tasks/S12.md"), None);
    assert_eq!(feature_of("specs/task-map.tsv"), None);
    assert_eq!(feature_of("docs/x.md"), None);
    assert_eq!(
        feature_in("/r/specs/closed/features/4-x/briefs/b.md"),
        Some(("4-x", "briefs/b.md"))
    );
    assert_eq!(feature_in("/r/specs/open/standalone-tasks/S4.md"), None);
    assert!(under("specs/open/features/451-x/plan.md"));
    assert_eq!(
        pathspecs_of("498"),
        [
            "specs/498-*",
            "specs/open/features/498-*",
            "specs/closed/features/498-*"
        ]
    );
    assert!(under("./specs/a"));
    assert!(!under("docs/specs/a"));
}

// Catches a revision's file read where the asking tree keeps the feature: one still flat at the revision, one moved, one it lacks; and
// a path matched by its parts.
#[test]
fn a_file_is_read_and_a_path_worded_wherever_its_feature_stands() {
    let t = TempDir::new("spec-dir-blobs");
    let root = t.path();
    git(root, &["init", "-q"]);
    mk(root, "specs/open/features/451-x");
    mk(root, "specs/closed/features/498-y");
    git(root, &["add", "-A"]);
    let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&name[..], &["commit", "-qm", "a"]].concat());
    let rels = [
        "open/features/451-x/plan.md",
        "closed/features/498-y/plan.md",
        "closed/features/498-y/spec.md",
    ];
    let read = blobs(root, "HEAD", &rels);
    let text = Some("a plan\n".to_owned());
    assert_eq!(rels.map(|r| read[r].clone()), [text.clone(), text, None]);
    assert_eq!(
        places("498-y", "spec.md"),
        [
            "specs/498-y/spec.md",
            "specs/open/features/498-y/spec.md",
            "specs/closed/features/498-y/spec.md"
        ]
    );
    for (path, today) in [
        ("specs/498-y/plan.md", "specs/498-y/plan.md"),
        ("specs/closed/features/498-y", "specs/498-y"),
        (
            "/r/specs/open/features/4*/plan/*.md",
            "/r/specs/4*/plan/*.md",
        ),
        ("specs/open", "specs"),
        ("specs/closed/", "specs"),
        ("/r/specs/open/features", "/r/specs"),
        ("specs/451-x/plan.md", "specs/451-x/plan.md"),
        (
            "specs/open/standalone-tasks/S1.md",
            "specs/open/standalone-tasks/S1.md",
        ),
        ("rust/a.rs", "rust/a.rs"),
    ] {
        assert_eq!(as_today(path), today);
    }
}

// The pattern a text is searched with, the folders a listing asks and a path read by its words name the same three places.
#[test]
fn the_pattern_the_folders_and_a_path_read_agree() {
    let whole = [r"^", PATTERN, r"(498-x)/tasks\.md$"].concat();
    let re = karo_text::regex::build(&whole).unwrap();
    for folder in folders() {
        let path = format!("{folder}498-x/tasks.md");
        assert!(re.is_match(&path).unwrap(), "{path}");
        assert_eq!(feature_of(&path), Some(("498-x", "tasks.md")));
    }
    assert!(!re.is_match("specs/open/498-x/tasks.md").unwrap());
}

// The standalone tasks' home is asked for as a feature by its key or its name, in the tree and at a revision, and is in no listing of the
// features. Its files stand under `open/` and `closed/` themselves, and it needs no tasks.md and no plan.md.
#[test]
fn the_standalone_tasks_home_is_found_as_a_feature_and_listed_as_none() {
    const HOME: &str = "specs/open/standalone-tasks";
    let t = TempDir::new("spec-dir-standalone");
    let root = t.path();
    git(root, &["init", "-q"]);
    mk(root, "specs/open/features/451-x");
    std::fs::create_dir_all(root.join(HOME)).unwrap();
    std::fs::write(root.join(HOME).join("S2.md"), "a task\n").unwrap();
    git(root, &["add", "-A"]);
    let as_t = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&as_t[..], &["commit", "-qm", "a"]].concat());
    for asked in ["standalone", "standalone-tasks"] {
        assert_eq!(one(root, asked), Some(root.join(HOME)));
        assert_eq!(dir(root, asked), root.join(HOME));
        assert_eq!(rel(root, asked), HOME);
        assert_eq!(rel_at(root, "HEAD", asked), HOME);
        assert_eq!(matching(root, asked), [root.join(HOME)]);
    }
    assert_eq!(all(root), [root.join("specs/open/features/451-x")]);
    assert_eq!(all_at(root, "HEAD"), ["specs/open/features/451-x"]);
    let home = root.join(HOME);
    assert!(has_tasks(&home) && has_plan(&home));
    // a feature whose tasks are files alone, with no tasks.md
    let filed = root.join("specs/open/features/452-filed");
    assert!(!has_tasks(&filed) && !has_plan(&filed));
    karo_os::testkit::tasks::put(&filed, "- [ ] T1 a\n");
    // and its sections in them, with no plan.md
    assert!(has_tasks(&filed) && has_plan(&filed));
    let bare = root.join("specs/open/features/451-none");
    assert!(!has_tasks(&bare) && !has_plan(&bare));
    assert_eq!(
        lookup::place_of(&home),
        (root.to_path_buf(), HOME.to_owned())
    );
    assert!(places("standalone-tasks", "S2.md").contains(&format!("{HOME}/S2.md")));
    let asked = ["standalone-tasks/S2.md", "standalone-tasks/S9.md"];
    let held = blobs(root, "HEAD", &asked);
    assert_eq!(held[asked[0]].as_deref(), Some("a task\n"));
    assert_eq!(held[asked[1]], None);
}

// Would catch: a text copied to each of its readers, or lost to the one that asks it a second time.
#[test]
fn a_text_is_handed_on_at_its_last_asking_and_copied_before_it() {
    let mut read: HashMap<String, Option<String>> = HashMap::from([
        ("a".to_owned(), Some("text a".to_owned())),
        ("b".to_owned(), Some("text b".to_owned())),
        ("none".to_owned(), None),
    ]);
    let at = read["a"].as_ref().map(|t| t.as_ptr());
    let got = handed(&mut read, &["a", "none", "gone", "a"]);
    let text = Some("text a".to_owned());
    assert_eq!(got, [text.clone(), None, None, text]);
    assert_eq!(got[3].as_ref().map(|t| t.as_ptr()), at, "the very text");
    assert_eq!(read.keys().collect::<Vec<_>>(), ["b"]);
}

// Catches a settings row that names a feature's file by its number and is read as a path: its file is found in whichever folder the
// feature stands, and a number two features share, or no feature has, names none.
#[test]
fn a_row_s_file_is_placed_where_its_feature_stands_and_known_by_either_form() {
    let t = TempDir::new("spec-dir-placed");
    let root = t.path();
    for d in [
        "open/features/498-y",
        "closed/features/196-x",
        "open/features/196-w",
    ] {
        mk(root, &format!("specs/{d}"));
    }
    let homes = lookup::features(lookup::At::Tree(root), lookup::Which::All).unwrap();
    for (said, at) in [
        ("F498/plan.md", "specs/open/features/498-y/plan.md"),
        ("F498/plan/*.md", "specs/open/features/498-y/plan/*.md"),
        ("specs/498-y/plan.md", "specs/open/features/498-y/plan.md"),
        ("196-x/a/b.md", "specs/closed/features/196-x/a/b.md"),
        ("F196/a.md", "F196/a.md"),
        ("F7/a.md", "F7/a.md"),
        ("docs/a.md", "docs/a.md"),
        ("README.md", "README.md"),
    ] {
        assert_eq!(placed(&homes, said), at);
    }
    let plan = "specs/open/features/498-y/plan.md";
    for said in [plan, "F498/plan.md", "498-y/plan.md"] {
        assert!(names(said, plan), "{said}");
    }
    for said in ["F498/spec.md", "F49/plan.md", "plan.md", ""] {
        assert!(!names(said, plan), "{said}");
    }
    assert!(names("docs/a.md", "docs/a.md") && !names("F498/a.md", "docs/a.md"));
}

// Catches a file of the feature that is missed, or one that is not asked for read.
#[test]
fn the_wanted_files_of_a_feature_are_read_at_a_revision() {
    let t = TempDir::new("spec-dir-texts");
    let root = t.path();
    git(root, &["init", "-q", "-b", "main"]);
    mk(root, "specs/open/features/498-y");
    mk(root, "specs/open/features/498-yy");
    let dir = root.join("specs/open/features/498-y");
    std::fs::create_dir_all(dir.join("plan")).unwrap();
    std::fs::write(dir.join("plan/01.md"), "a part\n").unwrap();
    std::fs::write(dir.join("spec.md"), "a spec\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "two features"]);
    std::fs::write(dir.join("plan.md"), "changed since\n").unwrap();
    let read = |home: &str| texts_at(root, "HEAD", home, &|p| p != "spec.md");
    let got = read("specs/open/features/498-y");
    let want = [("plan.md", "a plan\n"), ("plan/01.md", "a part\n")];
    let want = want.map(|(p, text)| (p.to_owned(), text.to_owned()));
    assert_eq!(got, HashMap::from(want));
    assert_eq!(read("specs/closed/features/498-y"), HashMap::new());
}
