// The repositories the crate's tests build, held in memory (`l7r_base::testkit::git`), their files on disk.

use l7r_base::tempdir::TempDir;
use l7r_base::testkit::git::{dated, run};
use l7r_gate_core::ci::fixtures::{git, put, scratch};

// A repository whose history is `commits` on `main`, each a commit of its files a second after the last, with `origin/main` at the
// commit of index `main_at` and the work tree and index at `main`. Answers each commit's id, oldest first.
pub fn built(tag: &str, commits: &[&[(&str, &str)]], main_at: usize) -> (TempDir, Vec<String>) {
    let root = scratch(tag);
    run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let committed = |(when, files): (u64, &&[(&str, &str)])| {
        for (path, body) in *files {
            put(&root, path, body);
        }
        git(&root, &["add", "-A"]);
        dated(Some(when), || {
            git(&root, &["commit", "-qm", "c", "--allow-empty"])
        });
        git(&root, &["rev-parse", "HEAD"])
    };
    let ids: Vec<String> = (1_763_000_000..).zip(commits).map(committed).collect();
    git(
        &root,
        &["update-ref", "refs/remotes/origin/main", &ids[main_at]],
    );
    (root, ids)
}

// A commit's id as `git rev-parse --short` gives it in a repository this small: its first seven characters.
pub fn short(id: &str) -> String {
    id[..7].to_owned()
}
