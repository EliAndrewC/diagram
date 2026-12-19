// `make tooling-home`: the names it moves, each refusal before anything moves, and a second run (feature 496 T17).

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{commit, git, put, scratch};
use l7r_records::checks::resolved;

use super::{cli, run, Reply};

const IGNORED: &str =
    "*.lock\n.specify/n.jsonl\n.specify/cache\n.tooling/n.jsonl\n.tooling/cache\n";

// A main checkout holding a tracked file, a ledger, its lock and a cache under `.specify/`, its ignore lines `ignored`.
fn mirror(tag: &str, ignored: &str) -> (TempDir, PathBuf) {
    let dir = scratch(tag);
    let m = resolved(&dir);
    git(&m, &["init", "-q", "-b", "main"]);
    git(&m, &["config", "user.email", "t@t"]);
    git(&m, &["config", "user.name", "t"]);
    commit(&m, ".gitignore", ignored);
    commit(&m, ".specify/affects.json", "{}\n");
    put(&m, ".specify/n.jsonl", "1\n");
    put(&m, ".specify/n.lock", "");
    put(&m, ".specify/cache/a/b", "b");
    (dir, m)
}

fn status(m: &Path) -> String {
    super::git(m, &["status", "--porcelain"]).unwrap()
}

fn unmoved(m: &Path, got: &Reply, why: &str) {
    assert_eq!(got.code, 2, "{}", got.stderr);
    assert!(got.stderr.contains("nothing moved"), "{}", got.stderr);
    assert!(got.stderr.contains(why), "{}", got.stderr);
    assert!(!m.join(".specify/n.jsonl").is_symlink() && !m.join(".tooling/n.jsonl").exists());
}

#[test]
fn every_ignored_name_moves_from_any_tree_and_git_shows_nothing() {
    let (_d, m) = mirror("tooling-home", IGNORED);
    put(&m, ".git/info/exclude", ".worktrees/\n");
    git(&m, &["worktree", "add", "-q", "--detach", ".worktrees/a"]);
    let got = cli(&[], &m.join(".worktrees/a"));
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got
        .stdout
        .contains("moved   .tooling/cache, .specify/cache a link to it\n"));
    assert!(got.stdout.contains("tooling-home: 3 name(s) in "));
    for name in ["n.jsonl", "n.lock", "cache"] {
        assert!(m.join(".specify").join(name).is_symlink(), "{name}");
        assert!(!m.join(".tooling").join(name).is_symlink(), "{name}");
    }
    assert!(m.join(".tooling/cache/a/b").is_file());
    assert!(!m.join(".specify/affects.json").is_symlink());
    assert_eq!(status(&m), "");
    // again: what moved stays, and a name first made at the old path since is moved
    put(&m, ".specify/later.lock", "");
    let again = cli(&[], &m);
    assert!(again.stdout.contains("already .tooling/n.jsonl\n"));
    assert!(again.stdout.contains("moved   .tooling/later.lock"));
    assert!(m.join(".tooling/n.jsonl").is_file());
}

#[test]
fn a_home_git_tracks_nothing_of_is_read_by_its_entries() {
    let (_d, m) = mirror("tooling-home-whole", IGNORED);
    git(&m, &["rm", "-q", ".specify/affects.json"]);
    git(&m, &["commit", "-qm", "gone"]);
    let got = cli(&[], &m);
    assert!(
        got.stdout.contains("tooling-home: 3 name(s) in "),
        "{}",
        got.stderr
    );
    assert_eq!(status(&m), "");
}

#[test]
fn a_name_git_would_show_once_moved_stops_the_run_before_it() {
    // a directory's line with its closing slash, which matches no link
    let slash = IGNORED.replace(".specify/cache\n", ".specify/cache/\n");
    let (_d, m) = mirror("tooling-home-slash", &slash);
    unmoved(
        &m,
        &cli(&[], &m),
        ".specify/cache is ignored as a directory alone (.gitignore:3:.specify/cache/)",
    );
    // the new path with no line, then with its line taken back
    for lines in [
        IGNORED.replace(".tooling/n.jsonl\n", ""),
        IGNORED.to_owned() + "!.tooling/n.jsonl\n",
    ] {
        put(&m, ".gitignore", &lines);
        let why = ".tooling/n.jsonl is ignored by no line of .gitignore";
        unmoved(&m, &cli(&[], &m), why);
    }
    // a name inside a tracked directory, and two files of one name
    let lines = IGNORED.to_owned() + ".specify/sub/x\n";
    put(&m, ".gitignore", &lines);
    commit(&m, ".specify/sub/kept", "x\n");
    put(&m, ".specify/sub/x", "x\n");
    put(&m, ".tooling/cache/other", "x\n");
    let got = cli(&[], &m);
    let why = ".specify/sub/x stands inside a directory git tracks";
    unmoved(&m, &got, why);
    unmoved(&m, &got, "/.tooling/cache both stand");
}

#[test]
fn a_run_beside_another_an_argument_and_a_disk_fault_are_refused() {
    let (_d, m) = mirror("tooling-home-refused", IGNORED);
    assert_eq!(cli(&["now".to_owned()], &m).code, 2);
    let plain = scratch("tooling-home-plain");
    assert!(cli(&[], &plain).stderr.contains("not a git repository"));
    let held = l7r_base::tool::flock_within(&m.join(".tooling/tooling-home.lock"), 1.0)
        .unwrap()
        .unwrap();
    unmoved(&m, &run(&m, 0.05), "another run holds");
    drop(held);
    std::fs::remove_dir_all(m.join(".tooling")).unwrap();
    put(&m, ".tooling", "a file\n");
    unmoved(&m, &run(&m, 0.05), "nothing moved");
}

#[test]
fn a_swap_the_disk_refuses_stops_the_run_and_says_what_stands() {
    use std::os::unix::fs::PermissionsExt as _;
    let (_d, m) = mirror("tooling-home-stopped", IGNORED);
    let mode = |n: u32| {
        std::fs::set_permissions(m.join(".specify"), std::fs::Permissions::from_mode(n)).unwrap();
    };
    mode(0o555);
    let got = cli(&[], &m);
    mode(0o755);
    assert_eq!(got.code, 1, "{}", got.stderr);
    assert!(got.stderr.contains("stopped at cache - "), "{}", got.stderr);
    assert!(!m.join(".specify/cache").is_symlink());
    // and the next run moves all three
    assert!(cli(&[], &m).stdout.contains("tooling-home: 3 name(s)"));
}

// An old home that is itself a file holds no name to move, and a git that cannot be started is said, never read as an empty listing.
#[test]
fn a_home_that_is_a_file_names_nothing_and_a_git_not_started_is_an_error() {
    let dir = scratch("tooling-home-file");
    let m = resolved(&dir);
    git(&m, &["init", "-q", "-b", "main"]);
    put(&m, ".specify", "a file\n");
    let got = cli(&[], &m);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.contains("tooling-home: 0 name(s) in "));
    assert!(m.join(".specify").is_file());
    // an argument no process can be given
    assert!(super::git(&m, &["status\0"]).is_err());
}
