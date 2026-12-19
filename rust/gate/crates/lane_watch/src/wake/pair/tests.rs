// The tier review's f226 of lane-169: a moved pair is merged with no side effect before the wait wakes over it - the files that
// stopped the handout still conflicting is a refusal that stands; a pair that merges, or conflicts only elsewhere, is served.

use std::path::Path;
use std::process::Command;

use l7r_shared::base_refused::Refused;
use l7r_shared::tempdir::TempDir;

use super::{still_refused, stopped, NO_RULE};
use l7r_gate_land::land::take_main::NOT_HELD;

// `git` in `repo`, its trimmed stdout; a failure panics.
pub(in crate::wake) fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "git {args:?}: {err}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// A commit on `parent` (none: a root) writing `files` (path, text), its sha; its subject names them, since two sides' commits of one
// second and subject are read as one change and its copy (489 T84).
pub(in crate::wake) fn commit(repo: &Path, parent: Option<&str>, files: &[(&str, &str)]) -> String {
    git(
        repo,
        &["checkout", "-q", "--detach", parent.unwrap_or("HEAD")],
    );
    for (path, text) in files {
        std::fs::write(repo.join(path), text).unwrap();
        git(repo, &["add", path]);
    }
    let subject = format!("c {files:?}");
    git(repo, &["commit", "-q", "--allow-empty", "-m", &subject]);
    git(repo, &["rev-parse", "HEAD"])
}

// A repository whose base holds `Makefile` and `notes`, its git directory the common directory the wait reads.
pub(in crate::wake) fn repo(t: &TempDir) -> (std::path::PathBuf, String) {
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    std::fs::write(repo.join("Makefile"), "a\n").unwrap();
    std::fs::write(repo.join("notes"), "n\n").unwrap();
    git(&repo, &["add", "Makefile", "notes"]);
    git(&repo, &["-c", "user.name=t", "commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);
    (repo, base)
}

// `repo`'s committer, for the trial merge's commit in its scratch tree (the clone has its own).
fn identity(repo: &Path) {
    for (key, value) in [
        ("user.name", "t"),
        ("user.email", "t@t"),
        ("commit.gpgsign", "false"),
    ] {
        git(repo, &["config", key, value]);
    }
}

fn refused(said: &str) -> Refused {
    Refused {
        develop: String::new(),
        main: String::new(),
        said: said.to_owned(),
    }
}

#[test]
fn the_files_a_refusal_stopped_in_are_read_from_what_it_said() {
    let said = "merge-main: origin/main NOT merged onto develop - the merge stops in Makefile (a file the carry has no rule for), dev/a.md - aborted, the tree back at develop\n";
    let got: Vec<(String, Option<String>)> = stopped(said).into_iter().collect();
    let want = [
        ("Makefile".to_owned(), Some(NO_RULE.to_owned())),
        ("dev/a.md".to_owned(), None),
    ];
    assert_eq!(got, want);
    assert!(stopped("CONFLICT (content): Makefile").is_empty());
    assert_eq!(stopped("the merge stops in x").len(), 1);
}

// RED FIRST (f229): a refusal that names no file - the merge that did not start, its commit failing, the archive rule's bare
// reason - reads as no file, so the wait holds it against any conflict; a why holding ", " or " - " splits no entry of its own.
#[test]
fn a_refusal_naming_no_file_reads_as_none_and_a_why_splits_nothing() {
    let line = |list: &str| {
        format!("merge-main: origin/main NOT merged onto develop - the merge stops in {list} - aborted, the tree back at develop\n")
    };
    for bare in [
        "no unmerged path: the merge did not start",
        "the merge's commit failed: error: x | fatal: y, z - q",
        "git show :2:specs/a/archive/index.json failed: fatal: path 'a b' does not exist (in 'HEAD'), see - here",
        "Makefile (a why never closed",
        "",
    ] {
        assert!(stopped(&line(bare)).is_empty(), "{bare}");
    }
    let got: Vec<String> = stopped(&line(
        "Makefile (both changed, no rule - a hand resolve), dev/a.md (x)",
    ))
    .into_keys()
    .collect();
    assert_eq!(got, ["Makefile", "dev/a.md"]);
}

// RED FIRST (f226): main moved by a landing while develop still lacks the merge - the Makefile still conflicts, so the refusal
// stands over the new pair; develop holding a merge of main, or a conflict only in a file that did not stop the door, is served.
#[test]
fn a_moved_pair_still_refuses_only_while_a_file_that_stopped_it_conflicts() {
    let t = TempDir::new("lane-wake-pair");
    let (repo, base) = repo(&t);
    let common = repo.join(".git");
    identity(&repo);
    let develop = commit(
        &repo,
        Some(&base),
        &[("Makefile", "develop\n"), ("notes", "d\n")],
    );
    let main = commit(&repo, Some(&base), &[("Makefile", "main\n")]);
    let landed = commit(&repo, Some(&main), &[("other", "landing\n")]);
    let r = refused(
        "merge-main: ... the merge stops in Makefile (a file the carry has no rule for) - aborted",
    );
    let still = still_refused(&common, &r, &develop, &landed).unwrap();
    let held = "the merge stops in Makefile (a file the carry has no rule for) - ";
    assert!(still.contains(held), "{still}");
    // the record's own form read back: the same file again, its why kept
    assert_eq!(
        stopped(&still).into_iter().collect::<Vec<_>>(),
        [("Makefile".to_owned(), Some(NO_RULE.to_owned()))]
    );
    // a record naming no file: any conflict stands
    assert!(still_refused(&common, &refused("CONFLICT"), &develop, &landed).is_some());
    // develop moved to a merge holding main: clean
    let merged = commit(&repo, Some(&develop), &[("Makefile", "both\n")]);
    git(
        &repo,
        &["merge", "-q", "--no-commit", "-s", "ours", &landed],
    );
    git(&repo, &["commit", "-q", "-m", "merge"]);
    let merged_tip = git(&repo, &["rev-parse", "HEAD"]);
    assert_ne!(merged, merged_tip);
    assert_eq!(still_refused(&common, &r, &merged_tip, &landed), None);
    // only `notes` conflicts now, which did not stop the door but stops its rules' trial (468 T258): held, `notes` named
    let main_notes = commit(&repo, Some(&base), &[("notes", "m\n")]);
    let dev_notes = commit(&repo, Some(&base), &[("notes", "x\n")]);
    let still = still_refused(&common, &r, &dev_notes, &main_notes).unwrap();
    let want = format!("stops in notes ({NOT_HELD}) - ");
    assert!(still.contains(&want), "{still}");
    // a pair git cannot read is no check: served, as before the check
    assert_eq!(
        still_refused(
            &common,
            &r,
            "0000000000000000000000000000000000000001",
            &landed
        ),
        None
    );
}

// RED FIRST (the tier review's f228 of lane-169): a stop the door's rules govern (the prose rule's "a line that is not prose")
// can pass on the moved pair while git's plain merge still lists its file, so it wakes once the pair moves; only a stop no rule
// can flip (no rule for the file, added or deleted by one side) holds the pair, and the record over it keeps that reason, so the
// hold reads back on the next pair.
#[test]
fn only_a_stop_no_rule_can_flip_holds_a_moved_pair() {
    let t = TempDir::new("lane-wake-pair-rule");
    let (repo, base) = repo(&t);
    let common = repo.join(".git");
    identity(&repo);
    let develop = commit(
        &repo,
        Some(&base),
        &[("notes", "d\n"), ("Makefile", "develop\n")],
    );
    let main = commit(
        &repo,
        Some(&base),
        &[("notes", "m\n"), ("Makefile", "main\n")],
    );
    // the door stopped in `notes` by a rule's reason, so the stop alone holds nothing: the rules' trial (468 T258) is asked, and
    // here it stops too - the record naming what it met (a pair it passes wakes: `a_moved_pair_wakes_only_once_...`)
    let prose = refused("merge-main: origin/main NOT merged onto develop - the merge stops in notes (a line that is not prose: x = 1;) - aborted, the tree back at develop\n");
    let tried = still_refused(&common, &prose, &develop, &main).unwrap();
    assert!(tried.contains(&format!("notes ({NOT_HELD}) - ")), "{tried}");
    // beside it a file the carry has no rule for: held, the record naming that stop with its reason
    let both = refused("merge-main: ... the merge stops in notes (a line that is not prose: y), Makefile (a file the carry has no rule for) - aborted");
    let still = still_refused(&common, &both, &develop, &main).unwrap();
    let held = "the merge stops in Makefile (a file the carry has no rule for) - ";
    assert!(still.contains(held), "{still}");
    assert!(still_refused(&common, &refused(&still), &develop, &main).is_some());
    // a file added or deleted by one side holds as well
    let one_side = refused("the merge stops in Makefile (added or deleted by one side) - aborted");
    assert!(still_refused(&common, &one_side, &develop, &main).is_some());
}

// RED FIRST (468 T258): at ~04:05Z 2026-12-06 the wait said the refusal over develop b7bfcc7144 stood no more once develop moved to
// 753d4b587f, the door having stopped in `rust/gate/crates/task/src/builder_queue/tests.rs` by the prose rule (`assert!(`) - a stop a
// rule governs, so the moved pair woke at once - and the next handout was refused on the same file. The moved pair is merged by the
// door's own rules first (a trial merge in a scratch tree, as the handout's): a stop the rules still meet holds it, recorded with
// its reason; a conflict the rules resolve, or main held by develop, is served.
#[test]
fn a_moved_pair_wakes_only_once_the_doors_own_rules_merge_it() {
    let t = TempDir::new("lane-wake-pair-trial");
    let (repo, first) = repo(&t);
    let common = repo.join(".git");
    identity(&repo);
    let texts = [("lib.rs", "assert!(base);\n"), ("doc.rs", "// base says\n")];
    let base = commit(&repo, Some(&first), &texts);
    let main = commit(&repo, Some(&base), &[("lib.rs", "assert!(main);\n")]);
    let develop = commit(&repo, Some(&base), &[("lib.rs", "assert!(develop);\n")]);
    let moved = commit(&repo, Some(&develop), &[("other", "a landing\n")]);
    let prose = refused("merge-main: origin/main NOT merged onto refs/heads/develop - the merge stops in lib.rs (a line that is not prose: `assert!(develop);`) - aborted, the tree back at refs/heads/develop\n");
    // develop moved, main still does not merge onto it: the refusal stands, recorded with the stop the door's rules meet
    let still = still_refused(&common, &prose, &moved, &main).unwrap();
    let want = "the merge stops in lib.rs (a line that is not prose: ";
    assert!(still.contains(want), "{still}");
    // a conflict only in a file the stop did not name, which the rules cannot resolve either: held, that file named
    let notes_main = commit(&repo, Some(&base), &[("notes", "m\n")]);
    let notes_dev = commit(&repo, Some(&base), &[("notes", "x\n")]);
    let still = still_refused(&common, &prose, &notes_dev, &notes_main).unwrap();
    let want = format!("the merge stops in notes ({NOT_HELD}) - ");
    assert!(still.contains(&want), "{still}");
    // git's plain merge conflicts where the rules resolve (the prose rule's comment lines): served
    let doc_main = commit(&repo, Some(&base), &[("doc.rs", "// base says more\n")]);
    let doc_dev = commit(&repo, Some(&base), &[("doc.rs", "// the base says\n")]);
    assert_eq!(still_refused(&common, &prose, &doc_dev, &doc_main), None);
    // develop holding main: served
    let holds = commit(&repo, Some(&main), &[("other", "x\n")]);
    assert_eq!(still_refused(&common, &prose, &holds, &main), None);
    // no scratch tree is left behind
    assert!(!git(&repo, &["worktree", "list"]).contains("l7r-lane-wait-trial"));
}

// RED FIRST (468 T260): a `make lane-wait` killed during its ~6 s trial merge left `<common>/l7r-lane-wait-trial-<pid>` (about
// 300 MB) and its worktree registration behind (2902fcb373's builder). The next wait's start removes the tree of a pid no longer
// running and prunes its registration, saying so on stderr; a live pid's tree (its own, or another wait's trial) is kept.
#[test]
fn a_dead_waits_trial_tree_is_removed_at_the_next_waits_start() {
    let t = TempDir::new("lane-wake-pair-sweep");
    let (repo, base) = repo(&t);
    let common = repo.join(".git");
    // a pid that ran and is gone: a child of this test, reaped - no signal is sent to anything
    let mut child = Command::new("true").spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let stale = common.join(format!("l7r-lane-wait-trial-{dead}"));
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &stale.to_string_lossy(),
            &base,
        ],
    );
    // a dead pid's tree the kill left before its registration: a bare directory
    let mut child = Command::new("true").spawn().unwrap();
    let bare_pid = child.id();
    child.wait().unwrap();
    let orphan = common.join(format!("l7r-lane-wait-trial-{bare_pid}"));
    std::fs::create_dir_all(orphan.join("sub")).unwrap();
    // a live pid's tree: this test's own
    let live = common.join(format!("l7r-lane-wait-trial-{}", std::process::id()));
    std::fs::create_dir_all(&live).unwrap();
    crate::log::append(
        &common,
        "2026-12-05T03:00:00Z",
        "owed",
        &serde_json::json!({"line": "lane: one"}),
    )
    .unwrap();
    let got = crate::wake::wait_cli(&common, &|k| (k != "HAND_IN_BASE").then(|| "0".to_owned()));
    assert_eq!((got.stdout.as_str(), got.code), ("lane: one\n", 0));
    assert!(!stale.exists() && !orphan.exists(), "{}", got.stderr);
    assert!(!git(&repo, &["worktree", "list"]).contains("l7r-lane-wait-trial"));
    assert!(live.exists());
    let said = format!(
        "lane: removed {} (its make lane-wait, pid {dead}, no longer runs)",
        stale.display()
    );
    assert!(got.stderr.contains(&said), "{}", got.stderr);
    assert!(
        got.stderr
            .contains(&format!("pid {bare_pid}, no longer runs")),
        "{}",
        got.stderr
    );
}

// A dead wait's trial tree the sweep cannot remove (a directory in it it may not write) is said with the hand step, and kept.
#[test]
fn a_trial_tree_that_cannot_be_removed_is_said() {
    use std::os::unix::fs::PermissionsExt as _;
    let t = TempDir::new("lane-wake-pair-sweep-ro");
    let common = t.path();
    let mut child = Command::new("true").spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let stale = common.join(format!("l7r-lane-wait-trial-{dead}"));
    let locked = stale.join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::write(locked.join("file"), "x").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    let said = super::sweep(common);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    let want = format!("lane: could not remove {} (its make lane-wait, pid {dead}, no longer runs) - remove it by hand", stale.display());
    assert_eq!(said, [want]);
    assert!(stale.exists());
}
