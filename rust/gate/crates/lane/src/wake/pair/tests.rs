//! The tier review's f226 of lane-169: a moved pair is merged with no side effect before the wait wakes over it - the files that
//! stopped the handout still conflicting is a refusal that stands; a pair that merges, or conflicts only elsewhere, is served.

use std::path::Path;
use std::process::Command;

use l7r_shared::base_refused::Refused;
use l7r_shared::tempdir::TempDir;

use super::{still_refused, stopped, NO_RULE};

/// `git` in `repo`, its trimmed stdout; a failure panics.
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

/// A commit on `parent` (none: a root) writing `files` (path, text), its sha.
pub(in crate::wake) fn commit(repo: &Path, parent: Option<&str>, files: &[(&str, &str)]) -> String {
    git(
        repo,
        &["checkout", "-q", "--detach", parent.unwrap_or("HEAD")],
    );
    for (path, text) in files {
        std::fs::write(repo.join(path), text).unwrap();
        git(repo, &["add", path]);
    }
    git(repo, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(repo, &["rev-parse", "HEAD"])
}

/// A repository whose base holds `Makefile` and `notes`, its git directory the common directory the wait reads.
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

/// RED FIRST (f229): a refusal that names no file - the merge that did not start, its commit failing, the archive rule's bare
/// reason - reads as no file, so the wait holds it against any conflict; a why holding ", " or " - " splits no entry of its own.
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

/// RED FIRST (f226): main moved by a landing while develop still lacks the merge - the Makefile still conflicts, so the refusal
/// stands over the new pair; develop holding a merge of main, or a conflict only in a file that did not stop the door, is served.
#[test]
fn a_moved_pair_still_refuses_only_while_a_file_that_stopped_it_conflicts() {
    let t = TempDir::new("lane-wake-pair");
    let (repo, base) = repo(&t);
    let common = repo.join(".git");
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
    // only `notes` conflicts now, which did not stop the door
    let main_notes = commit(&repo, Some(&base), &[("notes", "m\n")]);
    let dev_notes = commit(&repo, Some(&base), &[("notes", "x\n")]);
    assert_eq!(still_refused(&common, &r, &dev_notes, &main_notes), None);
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

/// RED FIRST (the tier review's f228 of lane-169): a stop the door's rules govern (the prose rule's "a line that is not prose")
/// can pass on the moved pair while git's plain merge still lists its file, so it wakes once the pair moves; only a stop no rule
/// can flip (no rule for the file, added or deleted by one side) holds the pair, and the record over it keeps that reason, so the
/// hold reads back on the next pair.
#[test]
fn only_a_stop_no_rule_can_flip_holds_a_moved_pair() {
    let t = TempDir::new("lane-wake-pair-rule");
    let (repo, base) = repo(&t);
    let common = repo.join(".git");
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
    // the door stopped in `notes` on a line, which the prose rule may merge on the moved pair: woken, though git still conflicts
    let prose = refused("merge-main: origin/main NOT merged onto develop - the merge stops in notes (a line that is not prose: x = 1;) - aborted, the tree back at develop\n");
    assert_eq!(still_refused(&common, &prose, &develop, &main), None);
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
