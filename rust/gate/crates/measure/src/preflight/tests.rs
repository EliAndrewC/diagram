// The phase and the tree check, with a stand-in for `make`.

use std::collections::BTreeMap;
use std::path::Path;

use super::{parse, run, seen_moves, stray_probes, tree, tree_moved, unseen, Asked, Tools};

fn git(dir: &Path, args: &[&str]) -> String {
    let done = karo_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args),
    )
    .unwrap();
    assert!(done.status.success());
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

const A: &str = "map-data/a.py";

fn repo(tag: &str) -> karo_os::tempdir::TempDir {
    let root = crate::checks::scratch(tag);
    std::fs::create_dir_all(root.join("map-data")).unwrap();
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(root.join(A), "x = 1\ny = 2\n").unwrap();
    std::fs::write(root.join("notes.md"), "n\n").unwrap();
    karo_gate_core::ci::fixtures::held(&root, &[]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    root
}

// A stand-in for `make` (exit 0, or 3 for the target named in `fail`).
fn tools(root: &Path, fail: &str) -> Tools {
    let make = root.join("fake-make");
    crate::write_executable(&make, &format!("#!/bin/sh\necho \"$@ most=$KARO_RECORD_PLACES_MOST\" >> {}/make-ran\n[ \"$2\" = \"{fail}\" ] && {{ echo make-out; echo make-err >&2; exit 3; }}\nexit 0\n", root.display()));
    crate::write_executable(
        &root.join("scripts/gates/karo-gate.sh"),
        "#!/bin/sh\nexit 0\n",
    );
    Tools {
        make: make.display().to_string(),
    }
}

fn asked(root: &Path) -> Asked {
    Asked {
        root: root.display().to_string(),
        ..Asked::default()
    }
}

fn go(a: &Asked, t: &Tools) -> (i32, String) {
    let mut out = Vec::new();
    let code = run(a, t, &mut out);
    (code, String::from_utf8_lossy(&out).into_owned())
}

fn snap_of(root: &Path, t: &Tools) -> String {
    let snap = root.join("snap.json").display().to_string();
    assert_eq!(
        go(
            &Asked {
                tree_snap: snap.clone(),
                ..asked(root)
            },
            t
        )
        .0,
        0
    );
    snap
}

#[test]
fn flags_are_read() {
    let a = parse(
        &[
            "--root",
            "r",
            "--tree-snap",
            "s",
            "--tree-check",
            "c",
            "--would-write",
            "w",
            "--content",
            "t",
            "--skip-quick",
            "--quiet",
            "--other",
        ]
        .map(str::to_owned),
    );
    assert_eq!(
        (
            a.root.as_str(),
            a.tree_snap.as_str(),
            a.tree_check.as_str(),
            a.would_write.as_str(),
            a.content.as_str()
        ),
        ("r", "s", "c", "w", "t")
    );
    assert!(a.skip_quick && a.quiet);
    assert_eq!(parse(&[]).root, ".");
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_tree_that_moves_while_the_gate_runs_is_named() {
    let root = repo("pf-moved");
    let t = tools(&root, "");
    std::fs::write(root.join("notes.md"), "an edit before the gate\n").unwrap();
    let snap = snap_of(&root, &t);
    let kept: BTreeMap<String, String> =
        serde_json::from_str(&std::fs::read_to_string(&snap).unwrap()).unwrap();
    assert_eq!(kept.keys().collect::<Vec<_>>(), ["HEAD", "notes.md"]);
    let check = Asked {
        tree_check: snap.clone(),
        ..asked(&root)
    };
    assert_eq!(go(&check, &t).0, 0);
    std::fs::write(root.join(A), "x = 9\n").unwrap();
    let (code, out) = go(&check, &t);
    assert!(code == 1 && out.contains(A) && out.starts_with("GATE NOT GREEN"));
    git(&root, &["commit", "-qam", "mid-gate"]);
    let (code, out) = go(&check, &t);
    assert!(code == 1 && out.contains(A));
    let quiet = Asked {
        quiet: true,
        tree_check: snap,
        ..asked(&root)
    };
    assert_eq!(go(&quiet, &t), (1, String::new()));
    let none = Asked {
        tree_check: root.join("missing.json").display().to_string(),
        ..asked(&root)
    };
    assert_eq!(go(&none, &t).0, 0);
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_head_that_cannot_be_read_stays_and_the_map_arithmetic_holds() {
    let root = repo("pf-head");
    let side = |s: &str| BTreeMap::from([("HEAD".to_owned(), s.repeat(40))]);
    assert_eq!(seen_moves(&root, &side("0"), &side("1")), ["HEAD"]);
    assert!(seen_moves(&root, &side("0"), &side("0")).is_empty());
    let a = BTreeMap::from([
        ("HEAD".to_owned(), "a".to_owned()),
        ("x".to_owned(), "1".to_owned()),
    ]);
    let b = BTreeMap::from([
        ("HEAD".to_owned(), "a".to_owned()),
        ("x".to_owned(), "2".to_owned()),
        ("y".to_owned(), "3".to_owned()),
    ]);
    assert_eq!(tree_moved(&a, &b), ["x", "y"]);
}

// Would catch one path git cannot hash, a deleted file or a new link to a folder, hiding an edit of any other made during the gate.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn an_edit_is_seen_beside_a_deleted_file_and_a_link_to_a_folder() {
    let root = repo("pf-beside");
    std::fs::create_dir_all(root.join("d")).unwrap();
    for name in ["a.md", "b.md", "d/c.md"] {
        std::fs::write(root.join(name), "1\n").unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "files"]);
    std::fs::remove_file(root.join("a.md")).unwrap();
    std::os::unix::fs::symlink("d", root.join("folder")).unwrap();
    git(&root, &["add", "folder"]);
    std::fs::write(root.join("b.md"), "2\n").unwrap();
    let before = tree(&root);
    std::fs::write(root.join("b.md"), "3\n").unwrap();
    assert_eq!(seen_moves(&root, &before, &tree(&root)), ["b.md"]);
    assert!(before["folder"].len() == 40 && before["a.md"] == "?");
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_tree_records_what_differs_and_not_what_the_gate_writes() {
    let root = repo("pf-tree");
    std::fs::create_dir_all(root.join("rust/phases")).unwrap();
    std::fs::write(root.join("rust/phases/known-seeds.txt"), "1\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "seeds"]);
    std::fs::write(root.join("rust/phases/known-seeds.txt"), "2\n").unwrap();
    assert_eq!(tree(&root).len(), 1);
    std::fs::write(root.join("notes.md"), "z\n").unwrap();
    let got = tree(&root);
    assert!(got["notes.md"].len() == 40 && got.len() == 2);
    std::fs::remove_file(root.join("notes.md")).unwrap();
    assert_eq!(tree(&root)["notes.md"], "?", "a path that cannot be hashed");
    // the seeds are the gate's own write under their folder's new name too
    karo_gate_core::ci::fixtures::settings_moved(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "moved"]);
    std::fs::write(root.join("rust/phases/known-seeds.txt"), "3\n").unwrap();
    assert_eq!(tree(&root).len(), 1);
}

// The gate-write guard asks this of a tree while its gate runs. With an entry's stat data stale, the read still leaves the tree's index as
// it was, so a commit made there at that moment does not meet its lock.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_tree_is_read_without_rewriting_the_index() {
    let root = repo("pf-tree-stale");
    std::fs::write(root.join("kept.md"), "k\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "kept"]);
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let file = std::fs::File::options()
        .write(true)
        .open(root.join("kept.md"))
        .unwrap();
    file.set_modified(old).unwrap();
    let index = || std::fs::read(root.join(".git/index")).unwrap();
    let before = index();
    assert_eq!(tree(&root).len(), 1);
    assert!(index() == before, "the tree's read rewrote the index");
}

fn change(path: &str, old: Option<&[u8]>, new: Option<&[u8]>) -> super::Change {
    (
        path.to_owned(),
        old.map(<[u8]>::to_vec),
        new.map(<[u8]>::to_vec),
    )
}

// Asserts GATE_PREFLIGHT_FIRST.unseen_changes.
#[test]
fn a_change_the_gate_does_not_see_does_not_move_the_tree() {
    let root = repo("pf-unseen");
    std::fs::create_dir(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/405-x/\"}",
    )
    .unwrap();
    let is = |c: super::Change| unseen(&root, std::slice::from_ref(&c)).contains(&c.0);
    assert!(is(change("notes.md", Some(b"a"), Some(b"a"))));
    assert!(is(change(
        "docs/generated/claims-index.json",
        Some(b"{}"),
        Some(b"{1}")
    )));
    assert!(is(change(
        "specs/open/features/405-x/found.jsonl",
        None,
        Some(b"r")
    )));
    // a new file that is none of the records is seen
    assert!(!is(change(
        "dev/cohort-log/20261021T1046Z-x.json",
        None,
        Some(b"{}")
    )));
    assert!(!is(change("notes.md", Some(b"a"), Some(b"b"))));
    assert!(!is(change(
        "specs/open/features/405-x/plan.md",
        Some(b"a"),
        Some(b"b")
    )));
    assert!(!is(change(
        "specs/open/features/406-y/tasks.md",
        Some(b"a"),
        Some(b"b")
    )));
    // a file of the active feature's rulings is a record as tasks.md is; another feature's, and a task's own file, are seen
    assert!(is(change(
        "specs/open/features/405-x/rulings/a.jsonl",
        None,
        Some(b"r")
    )));
    assert!(!is(change(
        "specs/open/features/406-y/rulings/a.jsonl",
        None,
        Some(b"r")
    )));
    let own = "specs/open/features/405-x/tasks/F405.T01.md";
    assert!(!super::is_rulings(own));
    assert!(!is(change(A, Some(b"a"), None)));
    // an edit of a docstring alone is seen: the bytes are compared, not what they mean
    assert!(!is(change(
        A,
        Some(b"\"\"\"a\"\"\""),
        Some(b"\"\"\"b\"\"\"")
    )));
    std::fs::write(root.join(".tooling/feature.json"), "not json").unwrap();
    assert!(!is(change(
        "specs/open/features/405-x/found.jsonl",
        Some(b"a"),
        Some(b"b")
    )));
}

// A pointer kept from before its feature's directory moved: the records are looked for where the feature stands now.
// Asserts GATE_PREFLIGHT_FIRST.unseen_changes.
#[test]
fn the_active_records_are_the_moved_feature_s() {
    let root = repo("pf-moved");
    std::fs::create_dir_all(root.join("specs/open/features/405-x")).unwrap();
    std::fs::create_dir(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/405-x/\"}",
    )
    .unwrap();
    let records = super::active_records(&root);
    assert!(records.contains("specs/open/features/405-x/found.jsonl"));
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_guards_question_about_a_write_is_answered() {
    let root = repo("pf-would");
    let t = tools(&root, "");
    let snap = snap_of(&root, &t);
    let content = root.join("c");
    std::fs::write(&content, "x = 1\ny = 2\n").unwrap();
    let ask = |rel: &str, from: &Path| Asked {
        tree_check: snap.clone(),
        would_write: rel.to_owned(),
        content: from.display().to_string(),
        ..asked(&root)
    };
    assert_eq!(go(&ask(A, &content), &t).0, 0);
    std::fs::write(&content, "z\n").unwrap();
    assert_eq!(go(&ask("notes.md", &content), &t).0, 1);
    assert_eq!(
        go(
            &Asked {
                content: String::new(),
                ..ask("docs/generated/claims-index.json", &content)
            },
            &t
        )
        .0,
        0
    );
    assert_eq!(
        go(
            &Asked {
                tree_check: root.join("missing").display().to_string(),
                ..ask(A, &content)
            },
            &t
        )
        .0,
        1
    );
    std::fs::write(root.join("notes.md"), "edited\n").unwrap();
    let edited = snap_of(&root, &t);
    assert_eq!(
        go(
            &Asked {
                tree_check: edited,
                ..ask("notes.md", &content)
            },
            &t
        )
        .0,
        1
    );
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_snapshot_that_cannot_be_written_fails() {
    let root = repo("pf-nosnap");
    let t = tools(&root, "");
    assert_eq!(
        go(
            &Asked {
                tree_snap: "/nonexistent/x/snap".to_owned(),
                ..asked(&root)
            },
            &t
        )
        .0,
        1
    );
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_pool_map_written_while_the_gate_ran_is_a_tree_move() {
    // a tracked map file moved under the gate is named, whatever wrote it
    let root = repo("pf-rolled");
    let d = root.join("pool/hamlets/kuwa");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("kuwa.json"), "{}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "maps"]);
    let t = tools(&root, "");
    let check = Asked {
        tree_check: snap_of(&root, &t),
        ..asked(&root)
    };
    std::fs::write(d.join("kuwa.json"), "{\"rolled\": 1}\n").unwrap();
    let (code, out) = go(&check, &t);
    assert!(code == 1 && out.contains("pool/hamlets/kuwa/kuwa.json"));
    assert!(!out.contains("re-rolled by the gate"));
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
#[test]
fn a_probe_test_left_in_the_tree_stops_the_gate() {
    let root = crate::checks::scratch("pf-probe");
    std::fs::create_dir_all(root.join("tests/tooling")).unwrap();
    assert!(stray_probes(&root).is_empty());
    std::fs::write(root.join("tests/tooling/test_zz_probe_a05.py"), "").unwrap();
    std::fs::write(
        root.join("tests/tooling/test_zz_probe_old.cpython-314.pyc"),
        "",
    )
    .unwrap();
    assert_eq!(stray_probes(&root), ["tests/tooling/test_zz_probe_a05.py"]);
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    let t = tools(&root, "");
    let (code, out) = go(&asked(&root), &t);
    assert!(code == 1 && out.contains("test_zz_probe_a05.py"));
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
#[test]
fn skip_quick_runs_no_quick_and_a_regenerated_file_is_named() {
    let root = repo("pf-skip");
    let mut t = tools(&root, "");
    let make = root.join("fake-make2");
    crate::write_executable(&make, &format!("#!/bin/sh\n[ \"$2\" = docs ] && echo more >> {}/notes.md\n[ \"$2\" = quick ] && touch {}/quick-ran\nexit 0\n", root.display(), root.display()));
    t.make = make.display().to_string();
    let (code, out) = go(
        &Asked {
            skip_quick: true,
            ..asked(&root)
        },
        &t,
    );
    assert!(code == 0 && out.contains("regenerated, commit them with the change:\n  notes.md"));
    assert!(!root.join("quick-ran").exists());
}

// One failing step stops the phase and is said. Each call builds a repository and fake tools of its own, so the steps are spread over
// several tests: together in one they would take longer than the tenth of a second a test is allowed.
fn fails_and_says(target: &str, words: &str) {
    let root = repo(&format!("pf-fail-{target}"));
    let t = tools(&root, target);
    let (code, out) = go(&Asked { ..asked(&root) }, &t);
    assert!(code == 1 && out.contains(words));
    if target != "quick" {
        assert!(out.contains("make-out") && out.contains("make-err"));
    }
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
#[test]
fn each_step_that_fails_stops_the_phase_and_says_so() {
    fails_and_says("docs", "`make docs` failed");
    fails_and_says("record", "the record does not build");
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
#[test]
fn a_failing_quick_stops_the_phase_and_says_so() {
    fails_and_says("quick", "`make quick` failed");
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main.
#[test]
fn an_unresolved_pointer_or_no_make_stops_the_phase() {
    let root = repo("pf-fail-pointers");
    let t = tools(&root, "");
    crate::write_executable(
        &root.join("scripts/gates/karo-gate.sh"),
        "#!/bin/sh\n[ \"$3\" = --selftest ] || exit 1\n",
    );
    let (code, out) = go(&Asked { ..asked(&root) }, &t);
    assert!(code == 1 && out.contains("a research pointer does not resolve"));
    let mut gone = tools(&root, "");
    gone.make = "/nonexistent/make".to_owned();
    assert_eq!(go(&Asked { ..asked(&root) }, &gone).0, 1);
}

// A pointer check that has stopped refusing anything passes every tree, so the phase asks its self-test first and stops there: a
// broken check is never taken for a clean tree.
// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main.
#[test]
fn the_pointer_check_proves_itself_before_it_is_believed() {
    let root = repo("pf-pointers-selftest");
    let t = tools(&root, "");
    let gate = root.join("scripts/gates/karo-gate.sh");
    let log = root.join("gate-ran");
    let logs = format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display());
    crate::write_executable(&gate, &logs);
    assert_eq!(go(&asked(&root), &t).0, 0);
    let both = format!(
        "check research-pointers --selftest\ncheck research-pointers {}\n",
        root.display()
    );
    assert_eq!(std::fs::read_to_string(&log).unwrap(), both);
    std::fs::remove_file(&log).unwrap();
    let broken =
        format!("{logs}[ \"$3\" = --selftest ] && {{ echo why-broken >&2; exit 1; }}\nexit 0\n");
    crate::write_executable(&gate, &broken);
    let (code, out) = go(&asked(&root), &t);
    assert!(code == 1 && out.contains("why-broken"));
    assert!(out.contains("the research pointer check's self-test failed"));
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "check research-pointers --selftest\n"
    );
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    karo_os::testkit::tools_elsewhere(&root, &root.join(".git/kept"));
    assert!(go(&asked(&root), &t).1.contains("why-broken"));
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_tree_outside_a_repository_says_nothing_and_an_unreadable_head_is_named() {
    let bare = karo_gate_core::ci::fixtures::no_repo("pf-norepo");
    assert_eq!(tree(&bare)["HEAD"], "");
    let root = repo("pf-headname");
    let t = tools(&root, "");
    let snap = root.join("h.json");
    std::fs::write(&snap, format!("{{\"HEAD\": \"{}\"}}", "0".repeat(40))).unwrap();
    let (code, out) = go(
        &Asked {
            tree_check: snap.display().to_string(),
            ..asked(&root)
        },
        &t,
    );
    assert!(code == 1 && out.contains("HEAD (a commit or a checkout)"));
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
#[test]
fn a_long_failure_shows_its_tail() {
    let root = repo("pf-long");
    let mut t = tools(&root, "");
    let make = root.join("fake-make3");
    crate::write_executable(
        &make,
        "#!/bin/sh\nhead -c 4000 /dev/zero | tr '\\\\0' x\nexit 3\n",
    );
    t.make = make.display().to_string();
    let (code, out) = go(&Asked { ..asked(&root) }, &t);
    assert!(code == 1 && out.matches('x').count() < 3100);
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
#[test]
fn a_root_that_is_not_there_stops_the_phase() {
    let root = karo_gate_core::ci::fixtures::no_repo("pf-noroot");
    let t = tools(
        &{
            std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
            root.to_path_buf()
        },
        "",
    );
    assert_eq!(
        go(
            &Asked {
                root: "/nonexistent/r".to_owned(),
                ..Asked::default()
            },
            &t
        )
        .0,
        1
    );
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_command_line_runs_the_snapshot() {
    let root = repo("pf-cli");
    let snap = root.join("s.json");
    let got = super::cli(
        &[
            "--root",
            &root.display().to_string(),
            "--tree-snap",
            &snap.display().to_string(),
        ]
        .map(str::to_owned),
    );
    assert_eq!(got.code, 0);
    assert!(snap.is_file());
}

// Asserts GATE_PREFLIGHT_FIRST.cheap_first.
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn the_phase_runs_its_steps_and_ends_clean() {
    let root = repo("pf-steps");
    let t = tools(&root, "");
    let (code, out) = go(&asked(&root), &t);
    assert!(code == 0 && out.contains("preflight: clean in"));
    let ran = std::fs::read_to_string(root.join("make-ran")).unwrap();
    assert!(
        ran.contains("docs")
            && ran.contains("glossary")
            && ran.contains("record CHECK=1 most=900")
            && ran.contains("quick FROM_PREFLIGHT=1")
    );
}

// Every landing is gated in the lane's tree at its commit. So what the coordinator writes in its own tree while that gate runs - `make
// task-add`'s plan stub, a measurement record committed, a fetch log appended, even an engine file edited - neither voids the gate's
// tree check nor moves the green-gate stamp's key. The same writes in the gated tree do both, and nothing but the
// landing writes there.
// Asserts GATE_PREFLIGHT_FIRST.unseen_changes.
#[test]
fn the_clone_s_writes_never_void_the_lane_tree_s_gate() {
    const PLAN: &str = "specs/open/features/461-x/plan.md";
    const FETCHED: &str = "research/source-attempts.jsonl";
    const RECORD: &str = "docs/process/NO_POLLING/measurements/2026-11-27/x/results.md";
    // an engine file the stamp's `karo` key covers; `A`, a `.py` file, is not covered
    const ENGINE: &str = "rust/phases/src/a.rs";
    let clone = repo("pf-lane-clone");
    for (path, text) in [
        (PLAN, "# plan\n"),
        (FETCHED, "{\"a\": 1}\n"),
        (ENGINE, "pub fn a() {}\n"),
    ] {
        std::fs::create_dir_all(clone.join(path).parent().unwrap()).unwrap();
        std::fs::write(clone.join(path), text).unwrap();
    }
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "the clone's records"]);
    let lane = crate::checks::scratch("pf-lane-tree");
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &lane.display().to_string(),
        ],
    );
    // (an empty directory git does not carry, where the stand-in launcher goes)
    std::fs::create_dir_all(lane.join("scripts/gates")).unwrap();
    let t = tools(&lane, "");
    let key = || crate::stamp::area_key_named(&lane, "karo").unwrap();
    let writes = |root: &Path| {
        let append = |path: &str, more: &str| {
            let was = std::fs::read_to_string(root.join(path)).unwrap();
            std::fs::write(root.join(path), was + more).unwrap();
        };
        append(PLAN, "### T99 (<why>)\n");
        append(FETCHED, "{\"b\": 2}\n");
        append(A, "z = 3\n");
        append(ENGINE, "pub fn z() {}\n");
        std::fs::create_dir_all(root.join(RECORD).parent().unwrap()).unwrap();
        std::fs::write(root.join(RECORD), "measured\n").unwrap();
        git(root, &["add", RECORD]);
        git(root, &["commit", "-qm", "a measurement record"]);
    };
    let (check, before) = (
        Asked {
            tree_check: snap_of(&lane, &t),
            ..asked(&lane)
        },
        key(),
    );
    writes(&clone);
    assert_eq!(go(&check, &t), (0, String::new()));
    assert_eq!(key(), before);
    writes(&lane);
    let (code, out) = go(&check, &t);
    assert_eq!(code, 1);
    for named in [PLAN, FETCHED, A, ENGINE, RECORD] {
        assert!(out.contains(named), "{named}: {out}");
    }
    assert_ne!(key(), before);
}
